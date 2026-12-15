#!/usr/bin/env python3
import argparse
import base64
import getpass
import hashlib
import json
import urllib.error
import urllib.parse
import urllib.request
import uuid
from datetime import datetime, timezone
from pathlib import Path


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


OPENER = urllib.request.build_opener(NoRedirect())


def request(base, path, auth=None, origin=None, method='GET', fields=None):
    headers = {'Cache-Control': 'no-cache'}
    if auth is not None:
        headers['Authorization'] = auth
    if origin is not None:
        headers['Origin'] = origin
    data = None
    if method == 'POST':
        headers['Content-Type'] = 'application/x-www-form-urlencoded'
        data = urllib.parse.urlencode(fields or {}).encode()
    req = urllib.request.Request(base + path, data=data, headers=headers, method=method)
    try:
        response = OPENER.open(req, timeout=90)
    except urllib.error.HTTPError as exc:
        response = exc
    with response:
        return response.status, response.headers, response.read()


def basic(user, password):
    return 'Basic ' + base64.b64encode(f'{user}:{password}'.encode()).decode('ascii')


def workspace(base, auth):
    status, _, body = request(base, '/api/atlas', auth)
    if status != 200:
        raise RuntimeError(f'Authenticated Atlas request returned HTTP {status}')
    graph = json.loads(body)
    nodes = sorted(graph['nodes'], key=lambda node: node['key'])
    edges = sorted(graph['edges'], key=lambda edge: (edge['kind'], edge['source'], edge['target']))
    if not nodes or len({n['key'] for n in nodes}) != len(nodes):
        raise RuntimeError('Expected a populated workspace with unique node keys')
    payload = json.dumps({'nodes': nodes, 'edges': edges}, sort_keys=True, ensure_ascii=False, separators=(',', ':'))
    counts = {
        'requirements': sum(n['kind'] == 'requirement' for n in nodes),
        'test_cases': sum(n['kind'] == 'test' for n in nodes),
        'requirement_dependencies': sum(e['kind'] == 'dependency' for e in edges),
        'requirement_test_links': sum(e['kind'] == 'association' for e in edges),
    }
    return {'sha256': hashlib.sha256(payload.encode()).hexdigest(), 'counts': counts}, nodes


def security(base, auth, wrong_auth, checks):
    before, nodes = workspace(base, auth)
    req = next(n for n in nodes if n['kind'] == 'requirement')
    test = next(n for n in nodes if n['kind'] == 'test')
    rid, tid = req['key'].split(':')[1], test['key'].split(':')[1]
    reads = ['/', '/requirements', '/requirements/new', f'/requirements/{rid}/edit',
             f'/requirements/{rid}/delete', '/test-cases', '/test-cases/new',
             f'/test-cases/{tid}/edit', f'/test-cases/{tid}/delete', '/relationships',
             '/coverage', '/impact', '/regression', '/atlas', '/api/atlas',
             f'/api/atlas/impact/{rid}', '/static/css/styles.css', '/static/css/atlas.css',
             '/static/js/shell.js', '/static/js/atlas.js']
    # Never target a real record for a negative deletion or edit request.
    dummy = str(max(int(n['key'].split(':')[1]) for n in nodes) + 1)
    posts = ['/requirements', f'/requirements/{dummy}/edit', f'/requirements/{dummy}/delete',
             '/test-cases', f'/test-cases/{dummy}/edit', f'/test-cases/{dummy}/delete',
             '/relationships/test-links', '/relationships/test-links/remove',
             '/relationships/dependencies', '/relationships/dependencies/remove', '/impact', '/regression']

    def check(label, path, expected, **kwargs):
        status, headers, body = request(base, path, **kwargs)
        passed = status == expected
        if expected == 401:
            passed &= headers.get('WWW-Authenticate', '').lower().startswith('basic ')
        if label == 'authenticated GET':
            passed &= 'no-store' in headers.get('Cache-Control', '').lower()
        if label == 'health GET':
            passed &= body == b'ok'
        checks.append({'case': label, 'path': path, 'expected': expected, 'actual': status, 'passed': bool(passed)})
        print(f'{label:28} {path:34} {status} {"PASS" if passed else "FAIL"}')
        return bool(passed)

    check('health GET', '/health', 200)
    check('health HEAD', '/health', 200, method='HEAD')
    for path in reads:
        check('unauthenticated GET', path, 401)
        check('unauthenticated HEAD', path, 401, method='HEAD')
        check('wrong credentials GET', path, 401, auth=wrong_auth)
        check('authenticated GET', path, 200, auth=auth)
    for path in posts:
        check('unauthenticated POST', path, 401, method='POST', origin=base)
        check('wrong credentials POST', path, 401, method='POST', auth=wrong_auth, origin=base)
        check('foreign origin POST', path, 403, method='POST', auth=auth, origin='https://untrusted.example')
        check('missing origin POST', path, 403, method='POST', auth=auth)
    # If any gate failed, stop before sending a valid creation payload.
    if all(c['passed'] for c in checks):
        code = 'QA18-' + uuid.uuid4().hex[:10]
        fields = {'code': code, 'title': 'Acceptance check', 'description': 'Synthetic negative test', 'criticality': '3'}
        for label, expected, kwargs in [
            ('valid body without auth', 401, {'origin': base}),
            ('valid body foreign origin', 403, {'auth': auth, 'origin': 'https://untrusted.example'}),
            ('valid body missing origin', 403, {'auth': auth}),
        ]:
            if not check(label, '/requirements', expected, method='POST', fields=fields, **kwargs):
                print(f'Unexpected result; inspect and remove only the synthetic record {code} if created.')
                break
        else:
            check('invalid criticality', '/requirements', 422, method='POST', fields=dict(fields, criticality='4'), auth=auth, origin=base)
    http = 'http://' + urllib.parse.urlsplit(base).netloc
    try:
        status, headers, _ = request(http, '/')  # Never send credentials over HTTP.
        destination = urllib.parse.urljoin(http + '/', headers.get('Location', ''))
        passed = status in (301, 302, 303, 307, 308) and urllib.parse.urlsplit(destination).scheme == 'https' and urllib.parse.urlsplit(destination).netloc == urllib.parse.urlsplit(base).netloc
        checks.append({'case': 'HTTP to HTTPS', 'actual': status, 'passed': passed})
    except urllib.error.URLError as exc:
        # A network failure is not sufficient proof of HTTPS enforcement.
        checks.append({'case': 'HTTP to HTTPS', 'actual': type(exc.reason).__name__, 'passed': False, 'note': 'Inconclusive; inspect manually'})
    after, _ = workspace(base, auth)
    checks.append({'case': 'workspace unchanged', 'passed': before == after})
    return {'before': before, 'after': after}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['security', 'snapshot'])
    parser.add_argument('--url', required=True, help='HTTPS origin without trailing slash')
    parser.add_argument('--user', default='testpilot-demo')
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--baseline', type=Path, help='Previous snapshot JSON to compare')
    args = parser.parse_args()
    parts = urllib.parse.urlsplit(args.url)
    if parts.scheme != 'https' or not parts.hostname or parts.username or parts.password or parts.path or parts.query or parts.fragment:
        parser.error('Provide an HTTPS origin without credentials, path, or trailing slash')
    if args.baseline and args.mode != 'snapshot':
        parser.error('--baseline is only valid for snapshots')
    auth = basic(args.user, getpass.getpass('Demonstration password: '))
    result = {'observed_at_utc': datetime.now(timezone.utc).isoformat(), 'url': args.url, 'mode': args.mode, 'checks': []}
    try:
        if args.mode == 'security':
            wrong = basic(args.user, 'invalid-' + uuid.uuid4().hex)
            result.update(security(args.url, auth, wrong, result['checks']))
            result['passed'] = all(c['passed'] for c in result['checks'])
        else:
            result['workspace'], _ = workspace(args.url, auth)
            result['passed'] = True
            if args.baseline:
                baseline = json.loads(args.baseline.read_text())
                result['baseline_match'] = baseline['url'] == args.url and baseline['workspace'] == result['workspace']
                result['passed'] = result['baseline_match']
    except Exception as exc:
        result['error_type'] = type(exc).__name__
        result['passed'] = False
        print(f'Check interrupted: {type(exc).__name__}; inspect the connection and configuration.')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + '\n')
    print(f'Evidence: {args.output}; passed: {result["passed"]}')
    if not result['passed']:
        raise SystemExit(1)


if __name__ == '__main__':
    main()