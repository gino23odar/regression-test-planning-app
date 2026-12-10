#!/usr/bin/env python3
"""Reproducible local HTTP benchmark and three-restart persistence check."""
import argparse
import contextlib
import json
import math
import os
import platform
import signal
import socket
import sqlite3
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

TABLES = ('requirements', 'test_cases', 'requirement_test_links', 'requirement_dependencies')

def request(base, path, data=None):
    body = urllib.parse.urlencode(data).encode() if data is not None else None
    with urllib.request.urlopen(base + path, data=body, timeout=10) as response:
        return response.status, response.read().decode('utf-8')

@contextlib.contextmanager
def server(binary, db):
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        port = sock.getsockname()[1]
    base = f'http://127.0.0.1:{port}'
    env = dict(os.environ, TESTPILOT_ADDR=f'127.0.0.1:{port}', TESTPILOT_DB=str(db))
    with tempfile.TemporaryFile() as log:
        process = subprocess.Popen([str(binary)], env=env, stdout=log, stderr=log)
        try:
            for _ in range(200):
                if process.poll() is not None:
                    log.seek(0)
                    raise RuntimeError(log.read().decode(errors='replace'))
                try:
                    if request(base, '/health') == (200, 'ok'):
                        break
                except OSError:
                    time.sleep(.05)
            else:
                raise RuntimeError('Server did not become ready')
            yield base
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    raise RuntimeError('Graceful shutdown timed out')
            if process.returncode != 0:
                log.seek(0)
                raise RuntimeError(f'Server exit {process.returncode}: {log.read().decode(errors="replace")}')

def snapshot(db):
    with sqlite3.connect(db) as conn:
        assert conn.execute('PRAGMA integrity_check').fetchone() == ('ok',)
        assert not conn.execute('PRAGMA foreign_key_check').fetchall()
        return {table: conn.execute(f'SELECT * FROM {table} ORDER BY 1, 2').fetchall() for table in TABLES}

def fixture(db):
    with sqlite3.connect(db) as conn:
        conn.execute('PRAGMA foreign_keys=ON')
        conn.executemany('INSERT INTO requirements(id,code,title,description,criticality) VALUES (?,?,?,?,?)',
                         [(i, f'R{i:03}', f'Requirement {i}', 'Synthetic benchmark', 1+(i%3)) for i in range(1,101)])
        conn.executemany('INSERT INTO test_cases(id,code,title,steps,expected_result,status) VALUES (?,?,?,?,?,?)',
                         [(i, f'T{i:03}', f'Test {i}', 'Execute synthetic step', 'Expected result', 'not run') for i in range(1,201)])
        conn.executemany('INSERT INTO requirement_dependencies(dependent_id,prerequisite_id) VALUES (?,?)',
                         [((i+offset-1)%100+1,i) for i in range(1,101) for offset in (1,2,3)])
        conn.executemany('INSERT INTO requirement_test_links(requirement_id,test_case_id) VALUES (?,?)',
                         [((i-1)%100+1,i) for i in range(1,201)])
    counts = {k:len(v) for k,v in snapshot(db).items()}
    assert counts == dict(requirements=100,test_cases=200,requirement_test_links=200,requirement_dependencies=300), counts
    return counts

def command(args):
    try:
        return subprocess.check_output(args, text=True, stderr=subprocess.STDOUT).strip()
    except (OSError, subprocess.CalledProcessError):
        return 'unavailable'

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary', default='target/release/testpilot')
    parser.add_argument('--output', default='quality-results/quality.json')
    args = parser.parse_args()
    binary = Path(args.binary).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix='testpilot-quality-') as temp:
        db = Path(temp)/'benchmark.db'
        with server(binary,db):
            pass
        counts = fixture(db)
        before = snapshot(db)
        times = []
        with server(binary,db) as base:
            for i in range(31):
                start = time.perf_counter()
                status, html = request(base,'/impact',{'changed_1':'1'})
                elapsed = (time.perf_counter()-start)*1000
                assert status == 200 and 'Affected requirements: 100' in html
                if i: times.append(elapsed)
        p95 = sorted(times)[math.ceil(.95*len(times))-1]
        for _ in range(3):
            with server(binary,db) as base:
                assert request(base,'/coverage')[0] == 200
            assert snapshot(db) == before
        result = {'host': {'platform':platform.platform(),'machine':platform.machine(),
                            'cpu':command(['lscpu']), 'memory':command(['free','-h']),
                            'rust':command(['rustc','--version']), 'commit':command(['git','rev-parse','HEAD'])},
                  'fixture':counts,'selection':'R001 (id 1)','warmups':1,'runs':30,
                  'durations_ms':times,'p95_ms':p95,'performance_pass':p95<=2000,
                  'restart_checks_passed':3,'persistence_pass':True}
    output=Path(args.output);output.parent.mkdir(parents=True,exist_ok=True)
    output.write_text(json.dumps(result,indent=2)+'\n')
    print(f'p95: {p95:.3f} ms; 3/3 restart checks passed; evidence: {output}')
    if p95>2000: raise SystemExit(1)

if __name__=='__main__': main()
