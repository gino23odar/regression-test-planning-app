#!/usr/bin/env python3
import argparse
import csv
import json
import os
import subprocess
import shutil
import traceback
import tempfile
from pathlib import Path
from selenium import webdriver
from selenium.webdriver.common.by import By
from selenium.webdriver.support.ui import Select, WebDriverWait
from verify_quality import server
from selenium.webdriver.support import expected_conditions as EC
from selenium.common.exceptions import StaleElementReferenceException

def run(browser,binary,root):
    db=root/'demo.db'; downloads=root/'downloads';downloads.mkdir()
    subprocess.run([str(binary),'--seed-demo'],env=dict(os.environ,TESTPILOT_DB=str(db)),check=True)
    if browser in ('chrome', 'chromium'):
        options=webdriver.ChromeOptions()
        options.add_argument('--headless=new')
        options.add_experimental_option('prefs',{'download.default_directory':str(downloads),'download.prompt_for_download':False})
        if browser == 'chromium':
            browser_path = (os.environ.get('TESTPILOT_CHROMIUM_BINARY') or
                            shutil.which('chromium') or shutil.which('chromium-browser'))
            if not browser_path:
                raise RuntimeError('Chromium executable not found; set TESTPILOT_CHROMIUM_BINARY.')
            options.binary_location = browser_path
            options.add_argument(f'--user-data-dir={root / "chromium-profile"}')
            options.add_argument('--disable-dev-shm-usage')
            options.add_argument('--remote-debugging-pipe')
            driver_path = os.environ.get('TESTPILOT_CHROMEDRIVER')
            if not driver_path and Path('/snap/bin/chromium.chromedriver').exists():
                driver_path = '/snap/bin/chromium.chromedriver'
            log_dir = Path.cwd() / 'quality-results'
            log_dir.mkdir(parents=True, exist_ok=True)
            service = webdriver.ChromeService(executable_path=driver_path, service_args=['--verbose'], log_output=str(log_dir / 'chromedriver.log'))
            driver = webdriver.Chrome(options=options, service=service)
        else:
            options.binary_location = os.environ.get('TESTPILOT_CHROME_BINARY') or shutil.which('google-chrome') or shutil.which('google-chrome-stable') or ''
            if not options.binary_location:
                raise RuntimeError('Google Chrome executable not found.')
            driver = webdriver.Chrome(options=options)
    else:
        options=webdriver.FirefoxOptions()
        options.add_argument('-headless')
        for key,value in {'browser.download.folderList':2,'browser.download.dir':str(downloads),'browser.download.useDownloadDir':True,'browser.helperApps.neverAsk.saveToDisk':'text/csv,application/csv,application/octet-stream'}.items():
            options.set_preference(key,value)
        firefox_path = os.environ.get('TESTPILOT_FIREFOX_BINARY')
        driver_path = os.environ.get('TESTPILOT_GECKODRIVER')
        snap_firefox = Path('/snap/firefox/current/usr/lib/firefox/firefox')
        if snap_firefox.is_file() and not firefox_path:
            firefox_path = str(snap_firefox)
            if not driver_path:
                for candidate in ('/snap/bin/geckodriver', '/snap/bin/firefox.geckodriver'):
                    if Path(candidate).exists():
                        driver_path = candidate
                        break
        if firefox_path:
            options.binary_location = firefox_path
        service = webdriver.FirefoxService(executable_path=driver_path) if driver_path else None
        driver = webdriver.Firefox(options=options, service=service)
    try:
        print(f'[{browser}] Started {driver.capabilities.get("browserName")} {driver.capabilities.get("browserVersion")}', flush=True)
        with server(binary,db) as base:
            wait = WebDriverWait(
                driver,
                15,
                ignored_exceptions=(StaleElementReferenceException,),
            )

            def ready():
                wait.until(
                    lambda d: d.execute_script("return document.readyState") == "complete"
                )

            def go(path):
                print(f'[{browser}] GET {path}', flush=True)
                driver.get(base + path)
                ready()

            def text():
                return wait.until(
                    lambda d: d.find_element(By.TAG_NAME, 'body').text
                )

            def field(name, value):
                element = wait.until(EC.element_to_be_clickable((By.ID, name)))
                element.clear()
                element.send_keys(value)

            def navigate_click(locator):
                element = wait.until(EC.element_to_be_clickable(locator))
                previous_page = driver.find_element(By.TAG_NAME, 'html')
                element.click()
                wait.until(EC.staleness_of(previous_page))
                ready()

            def click(label):
                print(f'[{browser}] Click {label}', flush=True)
                navigate_click((By.XPATH, f'//button[normalize-space()="{label}"]'))

            def link(label):
                print(f'[{browser}] Link {label}', flush=True)
                locator = (By.LINK_TEXT, label)
                if label == 'Download CSV':
                    wait.until(EC.element_to_be_clickable(locator)).click()
                else:
                    navigate_click(locator)

            def select(name, code):
                control = Select(wait.until(EC.element_to_be_clickable((By.ID, name))))
                control.select_by_visible_text(
                    next(o.text for o in control.options if o.text.startswith(code + ' —'))
                )

            go('/')
            wait.until(EC.presence_of_element_located(
                (By.CSS_SELECTOR, '#workspace-nav a[href="/"][aria-current="page"]')
            ))
            toggle = (By.ID, 'sidebar-toggle')
            wait.until(EC.element_to_be_clickable(toggle)).click()
            assert driver.find_element(*toggle).get_attribute('aria-pressed') == 'true'
            driver.refresh()
            ready()
            wait.until(lambda d: d.find_element(*toggle).get_attribute('aria-pressed') == 'true')
            wait.until(EC.element_to_be_clickable(toggle)).click()
            assert driver.find_element(*toggle).get_attribute('aria-pressed') == 'false'
            original_size = driver.get_window_size()
            try:
                driver.set_window_size(390, 844)
                assert driver.execute_script(
                    'return document.documentElement.scrollWidth <= window.innerWidth'
                ), 'Overview has horizontal page overflow'
                go('/requirements')
                assert driver.execute_script(
                    'return document.documentElement.scrollWidth <= window.innerWidth'
                ), 'Requirements page has horizontal page overflow'
            finally:
                driver.set_window_size(original_size['width'], original_size['height'])
            go('/atlas')
            wait.until(lambda d: d.find_element(By.ID, 'atlas-summary').text == '13 records · 13 relationships')
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node')) == 13
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-edge.dependency[marker-end]')) == 4
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-edge.association:not([marker-end])')) == 9
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node.gap')) == 2
            assert driver.find_element(By.CSS_SELECTOR, '#workspace-nav a[aria-current="page"]').get_attribute('href').endswith('/atlas')
            first = driver.find_element(By.CSS_SELECTOR, '.atlas-node[data-key="requirement:1"]')
            driver.execute_script('arguments[0].focus()', first)
            wait.until(EC.visibility_of_element_located((By.ID, 'atlas-tooltip')))
            assert 'Authorise payment' in driver.find_element(By.ID, 'atlas-tooltip').text
            before = driver.find_element(By.ID, 'atlas-zoom').text
            driver.find_element(By.ID, 'atlas-minus').click()
            assert driver.find_element(By.ID, 'atlas-zoom').text != before
            driver.find_element(By.ID, 'atlas-reset').click()
            assert driver.find_element(By.ID, 'atlas-zoom').text == before
            driver.find_element(By.CSS_SELECTOR, '#atlas-list summary').click()
            assert len(driver.find_elements(By.CSS_SELECTOR, '#atlas-records li')) == 13
            assert len(driver.find_elements(By.CSS_SELECTOR, '#atlas-links li')) == 13
            # Interactive Atlas verification follows the original graph checks.
            driver.find_element(By.CSS_SELECTOR, '#atlas-list summary').click()
            first = driver.find_element(By.CSS_SELECTOR, '.atlas-node[data-key="requirement:1"]')
            driver.execute_script('arguments[0].focus()', first)
            first.send_keys('\ue007')
            wait.until(EC.visibility_of_element_located((By.ID, 'atlas-inspector')))
            assert driver.find_element(By.ID, 'atlas-detail-title').text == 'Authorise payment'
            assert 'Structural coverage' in driver.find_element(By.ID, 'atlas-detail-fields').text
            driver.find_element(By.ID, 'atlas-impact').click()
            wait.until(lambda d: '5 affected requirements · 6 linked tests' in d.find_element(By.ID, 'atlas-impact-status').text)
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node.is-highlighted')) == 11
            driver.find_element(By.ID, 'atlas-clear').click()
            field('atlas-search', 'receipt')
            Select(driver.find_element(By.ID, 'atlas-search-results')).select_by_value('requirement:3')
            driver.find_element(By.ID, 'atlas-find').click()
            assert driver.find_element(By.ID, 'atlas-detail-code').text == 'R03'
            driver.find_element(By.ID, 'atlas-focus').click()
            Select(driver.find_element(By.ID, 'atlas-depth')).select_by_value('1')
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node.is-dimmed')) > 0
            Select(driver.find_element(By.ID, 'atlas-type')).select_by_value('gap')
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node:not(.is-filtered)')) == 2
            Select(driver.find_element(By.ID, 'atlas-type')).select_by_value('fail')
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-node:not(.is-filtered)')) == 2
            driver.find_element(By.ID, 'atlas-clear').click()
            Select(driver.find_element(By.ID, 'atlas-edge-type')).select_by_value('dependency')
            assert len(driver.find_elements(By.CSS_SELECTOR, '.atlas-edge:not(.is-filtered)')) == 4
            driver.find_element(By.ID, 'atlas-clear').click()
            test_node = driver.find_element(By.CSS_SELECTOR, '.atlas-node[data-key="test:1"]')
            driver.execute_script('arguments[0].focus()', test_node)
            test_node.send_keys('\ue007')
            assert driver.find_element(By.ID, 'atlas-detail-code').text == 'T01'
            assert 'Expected result' in driver.find_element(By.ID, 'atlas-detail-fields').text
            assert not driver.find_element(By.ID, 'atlas-impact').is_displayed()
            driver.find_element(By.ID, 'atlas-clear').click()
            # Workspace redesign: live summary and local filters.
            go('/')
            for key, expected in {'requirements':'6','tests':'7','coverage':'66.7%','gaps':'2','pass':'3','fail':'2','blocked':'1','not-run':'1'}.items():
                assert driver.find_element(By.ID, f'dashboard-{key}').text == expected
            go('/requirements')
            wait.until(EC.visibility_of_element_located((By.ID, 'requirements-table-search')))
            field('requirements-table-search', 'receipt')
            assert driver.find_element(By.ID, 'requirements-table-count').text == '1 of 6 records'
            driver.find_element(By.CSS_SELECTOR, '[data-record-filter="requirements-table"] button').click()
            Select(driver.find_element(By.ID, 'requirements-table-filter')).select_by_value('uncovered')
            assert driver.find_element(By.ID, 'requirements-table-count').text == '2 of 6 records'
            field('requirements-table-search', 'no-such-record-xyz')
            assert driver.find_element(By.ID, 'requirements-table-empty').is_displayed()
            driver.find_element(By.CSS_SELECTOR, '[data-record-filter="requirements-table"] button').click()
            assert driver.find_element(By.ID, 'requirements-table-count').text == '6 of 6 records'
            go('/test-cases')
            wait.until(EC.visibility_of_element_located((By.ID, 'test-cases-table-filter')))
            Select(driver.find_element(By.ID, 'test-cases-table-filter')).select_by_value('fail')
            assert driver.find_element(By.ID, 'test-cases-table-count').text == '2 of 7 records'
            driver.find_element(By.CSS_SELECTOR, '[data-record-filter="test-cases-table"] button').click()
            assert driver.find_element(By.ID, 'test-cases-table-count').text == '7 of 7 records'
            original_size = driver.get_window_size()
            try:
                driver.set_window_size(390, 844)
                for path in ['/', '/requirements', '/test-cases', '/relationships', '/coverage', '/impact', '/regression']:
                    go(path)
                    assert driver.execute_script('return document.documentElement.scrollWidth <= window.innerWidth'), f'Horizontal page overflow: {path}'
            finally:
                driver.set_window_size(original_size['width'], original_size['height'])
            go('/requirements/new')
            wait.until(EC.presence_of_element_located(
                (By.CSS_SELECTOR, '#workspace-nav a[href="/requirements"][aria-current="page"]')
            ))
            for key,value in {'code':'R99','title':'Browser check','description':'Temporary requirement','criticality':'2'}.items():field(key,value)
            click('Save requirement');assert 'R99' in text(), f'Requirement R99 missing: {text()}'
            link('Edit R99');field('title','Browser check edited');click('Save requirement');assert 'Browser check edited' in text(), f'Edited title missing: {text()}'
            go('/test-cases/new')
            for key,value in {'code':'T99','title':'Browser test','steps':'Run check','expected_result':'Works'}.items():field(key,value)
            Select(wait.until(EC.element_to_be_clickable((By.ID, 'status')))).select_by_value('fail');click('Save test case');assert 'T99' in text(), f'Test T99 missing: {text()}'
            link('Edit T99');Select(wait.until(EC.element_to_be_clickable((By.ID, 'status')))).select_by_value('pass');click('Save test case')
            go('/relationships');select('requirement_id','R99');select('test_case_id','T99');click('Link test case');assert 'R99' in text() and 'T99' in text(), f'Link missing: {text()}'
            select('dependent_id','R99');select('prerequisite_id','R01');click('Add dependency')
            navigate_click((By.CSS_SELECTOR, 'button[aria-label="Remove dependency R99 on R01"]'))
            navigate_click((By.CSS_SELECTOR, 'button[aria-label="Unlink T99 from R99"]'))
            go('/test-cases');link('Delete T99');click('Confirm deletion');assert 'T99' not in text(), f'Test T99 still present: {text()}'
            go('/requirements');link('Delete R99');click('Confirm deletion');assert 'R99' not in text(), f'Requirement R99 still present: {text()}'
            go('/coverage');assert driver.find_element(By.ID,'coverage-percentage').text=='66.7%', f'Coverage mismatch: {text()}'
            go('/impact');wait.until(EC.element_to_be_clickable((By.CSS_SELECTOR, 'input[name="changed_1"]'))).click();click('Analyse impact');assert 'Affected requirements: 5' in text(), f'Impact mismatch: {text()}'
            click('Generate regression plan');assert 'Ranked tests: 6' in text() and 'Coverage gaps: 2' in text(), f'Plan mismatch: {text()}'
            rows=driver.find_elements(By.CSS_SELECTOR,'section[aria-labelledby="ranked-tests"] tbody tr')
            codes=[r.find_elements(By.TAG_NAME,'td')[1].text for r in rows];assert codes==['T01','T03','T02','T07','T04','T05'],codes
            link('Download CSV');file=downloads/'testpilot-regression.csv'
            WebDriverWait(driver,20).until(lambda _:file.exists() and not list(downloads.glob('*.part')) and not list(downloads.glob('*.crdownload')))
            with file.open(encoding='utf-8-sig',newline='') as stream: records=list(csv.DictReader(stream))
            assert [r['code'] for r in records if r['kind']=='test']==codes
            assert [r['code'] for r in records if r['kind']=='gap']==['R04','R06']
            assert len([r for r in records if r['kind']=='affected'])==5
            return {'browser':browser,'webdriver_browser_name':driver.capabilities['browserName'],'version':driver.capabilities['browserVersion'],'passed':True,'ui_foundation_passed':True,'ranked_codes':codes,'atlas_foundation_passed':True,'interactive_atlas_passed':True,'workspace_redesign_passed':True}
    except Exception:
        print(f'[{browser}] Last URL: {driver.current_url}', flush=True)
        raise
    finally:
        driver.quit()

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--binary',default='target/release/testpilot');parser.add_argument('--output',default='quality-results/browsers.json');parser.add_argument('--browsers',nargs='+',choices=('chromium','chrome','firefox'),default=['chrome','firefox']);args=parser.parse_args()
    binary=Path(args.binary).resolve(strict=True);results=[]
    for browser in args.browsers:
        try:
            with tempfile.TemporaryDirectory(prefix='testpilot-browser-', dir=Path.home()) as temp:results.append(run(browser,binary,Path(temp)))
        except Exception as exc:
            traceback.print_exc()
            results.append({'browser':browser,'passed':False,'error':f'{type(exc).__name__}: {exc}', 'traceback':traceback.format_exc()})
    output=Path(args.output);output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(results,indent=2)+'\n');print(json.dumps(results,indent=2))
    if not all(r['passed'] for r in results):raise SystemExit(1)

if __name__=='__main__':main()