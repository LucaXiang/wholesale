-- Cash and stock commit before printer I/O. A crashed attempt is visible, never auto-replayed.
CREATE TABLE receipt_attempts (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    sale_id BIGINT NOT NULL REFERENCES retail_sales(id),
    refund BOOLEAN NOT NULL,
    operator_id BIGINT NOT NULL,
    is_copy BOOLEAN NOT NULL,
    status TEXT NOT NULL DEFAULT 'sending' CHECK (status IN ('sending','submitted','unconfirmed')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    finished_at TIMESTAMPTZ
);
CREATE INDEX receipt_attempts_latest ON receipt_attempts(sale_id,refund,id DESC);
CREATE UNIQUE INDEX receipt_first_print ON receipt_attempts(sale_id,refund) WHERE NOT is_copy;
