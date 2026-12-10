INSERT INTO requirements (code, title, description, criticality) VALUES
('R01','Authorise payment','Validate payment details and obtain authorisation from the payment provider.',3),
('R02','Confirm checkout','Display confirmation after a successful payment.',2),
('R03','Generate receipt','Generate a receipt containing the approved transaction details.',2),
('R04','Refund eligibility','Determine whether a completed transaction qualifies for a refund.',3),
('R05','Transaction report','Show completed transactions in the reporting interface.',1),
('R06','Notify customer','Send an order confirmation after checkout completes.',1);

INSERT INTO test_cases (code, title, steps, expected_result, status) VALUES
('T01','Declined payment','Enter a declined test card and submit payment.','Payment rejected with a readable error; no order confirmed.','fail'),
('T02','Successful payment','Enter valid test card details and submit payment.','Payment authorised.','pass'),
('T03','Payment to checkout handoff','Complete payment and open checkout confirmation.','Confirmation contains the approved transaction reference.','blocked'),
('T04','Checkout refresh','Complete checkout and refresh the confirmation page.','Confirmation remains visible without another charge.','not run'),
('T05','Receipt contents','Complete checkout and download the receipt.','Receipt contains the correct amount and transaction reference.','pass'),
('T06','Transaction report filter','Open the report and filter by transaction date.','Only matching completed transactions are shown.','pass'),
('T07','Confirmation and receipt consistency','Compare the checkout confirmation with the generated receipt.','Both display the same order reference and amount.','fail');

INSERT INTO requirement_test_links (requirement_id, test_case_id)
SELECT r.id, t.id FROM requirements r CROSS JOIN test_cases t
WHERE (r.code, t.code) IN (('R01','T01'),('R01','T02'),('R01','T03'),('R02','T03'),('R02','T04'),('R03','T05'),('R05','T06'),('R02','T07'),('R03','T07'));

INSERT INTO requirement_dependencies (dependent_id, prerequisite_id)
SELECT d.id, p.id FROM requirements d CROSS JOIN requirements p
WHERE (d.code,p.code) IN (('R02','R01'),('R03','R02'),('R04','R01'),('R06','R02'));
