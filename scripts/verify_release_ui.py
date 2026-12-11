#!/usr/bin/env python3
import argparse
import json
import os
import shutil
import sqlite3
import tempfile
import time
from pathlib import Path
from selenium import webdriver
from selenium.webdriver.support.ui import WebDriverWait
from selenium.webdriver.common.by import By
from verify_quality import server, fixture, command


def browser_driver(name, root):
    if name == 'firefox':
        options = webdriver.FirefoxOptions()
        options.add_argument('-headless')
        binary = os.getenv('TESTPILOT_FIREFOX_BINARY')
        driver = os.getenv('TESTPILOT_GECKODRIVER')
        snap = Path('/snap/firefox/current/usr/lib/firefox/firefox')
        if not binary and snap.is_file():
            binary = str(snap)
            if not driver:
                driver = next((str(p) for p in map(Path, ['/snap/bin/geckodriver', '/snap/bin/firefox.geckodriver']) if p.exists()), None)
        if binary:
            options.binary_location = binary
        return webdriver.Firefox(options=options, service=webdriver.FirefoxService(executable_path=driver) if driver else None)
    options = webdriver.ChromeOptions()
    options.add_argument('--headless=new')
    if name == 'chromium':
        binary = os.getenv('TESTPILOT_CHROMIUM_BINARY') or shutil.which('chromium') or shutil.which('chromium-browser')
        if not binary:
            raise RuntimeError('Chromium not installed')
        options.binary_location = binary
        options.add_argument(f'--user-data-dir={root / "chromium-profile"}')
        options.add_argument('--disable-dev-shm-usage')
        options.add_argument('--remote-debugging-pipe')
        driver = os.getenv('TESTPILOT_CHROMEDRIVER')
        if not driver and Path('/snap/bin/chromium.chromedriver').exists():
            driver = '/snap/bin/chromium.chromedriver'
        return webdriver.Chrome(options=options, service=webdriver.ChromeService(executable_path=driver))
    binary = os.getenv('TESTPILOT_CHROME_BINARY') or shutil.which('google-chrome') or shutil.which('google-chrome-stable')
    if not binary:
        raise RuntimeError('Google Chrome not installed')
    options.binary_location = binary
    return webdriver.Chrome(options=options)


def run(name, binary, root):
    db = root / 'scale.db'
    with server(binary, db):
        pass
    counts = fixture(db)
    driver = browser_driver(name, root)
    try:
        driver.set_window_size(1440, 900)
        wait = WebDriverWait(driver, 30)
        with server(binary, db) as base:
            timings = []
            for _ in range(3):
                start = time.perf_counter()
                driver.get(base + '/atlas')
                wait.until(lambda d: len(d.find_elements(By.CSS_SELECTOR, '.atlas-node')) == 300 and d.find_element(By.ID, 'atlas-fit').is_enabled())
                timings.append((time.perf_counter() - start) * 1000)
                assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-edge')) == 500
            driver.find_element(By.ID, 'atlas-minus').click()
            driver.find_element(By.ID, 'atlas-fit').click()
            audit = []
            for path in ['/','/requirements','/requirements/new','/requirements/1/edit','/requirements/1/delete','/test-cases','/test-cases/new','/test-cases/1/edit','/test-cases/1/delete','/relationships','/coverage','/impact','/regression','/atlas']:
                driver.get(base + path)
                if path == '/atlas':
                    wait.until(lambda d: d.find_element(By.ID,'atlas-fit').is_enabled())
                controls = driver.find_elements(By.CSS_SELECTOR, 'input:not([type=hidden]),select,textarea,button')
                visible = [c for c in controls if c.is_displayed()]
                unnamed = [c.get_attribute('outerHTML')[:240] for c in visible if not c.accessible_name.strip()]
                audit.append({'route':path,'visible_controls':len(visible),'unnamed':unnamed})
            with sqlite3.connect(db) as conn:
                conn.execute("INSERT INTO requirements(code,title,description,criticality) VALUES ('EXTRA','Extra','Synthetic',1)")
            driver.get(base + '/atlas')
            wait.until(lambda d: d.find_element(By.ID,'atlas-list').get_attribute('open') is not None)
            assert len(driver.find_elements(By.CSS_SELECTOR,'#atlas-records li')) == 301
            assert len(driver.find_elements(By.CSS_SELECTOR,'#atlas-links li')) == 500
            assert not driver.find_element(By.ID,'atlas-canvas').is_displayed()
            return {'browser':name,'version':driver.capabilities.get('browserVersion'),'fixture':counts,'load_to_ready_ms':timings,'scale_passed':True,'oversize_fallback_passed':True,'accessible_name_audit':audit,'accessible_name_sample_passed':not any(a['unnamed'] for a in audit)}
    finally:
        driver.quit()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--binary',default='target/release/testpilot')
    parser.add_argument('--browsers',nargs='+',choices=['chromium','chrome','firefox'],default=['firefox'])
    parser.add_argument('--output',default='quality-results/release-ui.json')
    args = parser.parse_args()
    binary = Path(args.binary).resolve(strict=True)
    results = []
    for name in args.browsers:
        try:
            with tempfile.TemporaryDirectory(prefix='testpilot-release-',dir=Path.home()) as tmp:
                results.append(run(name,binary,Path(tmp)))
        except Exception as exc:
            results.append({'browser':name,'error':f'{type(exc).__name__}: {exc}'})
    result = {'commit':command(['git','rev-parse','HEAD']),'results':results}
    output = Path(args.output); output.parent.mkdir(parents=True,exist_ok=True)
    output.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
    if not all(r.get('scale_passed') and r.get('oversize_fallback_passed') and r.get('accessible_name_sample_passed') for r in results):
        raise SystemExit(1)

if __name__ == '__main__':
    main()
