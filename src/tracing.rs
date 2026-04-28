use tracing_subscriber::FmtSubscriber;

pub fn init_tracing() {
    let subscriber = FmtSubscriber::builder()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .finish();

    let _ = tracing::subscriber::set_global_default(subscriber);
}

pub fn log_request(
    service: &str,
    method: &str,
    path: &str,
    status: u16,
    latency_ms: u64,
    upstream: &str,
    client_ip: &str,
    request_id: &str,
) {
    tracing::info!(
        service = service,
        method = method,
        path = path,
        status = status,
        latency_ms = latency_ms,
        upstream = upstream,
        client_ip = client_ip,
        request_id = request_id,
        "request_completed"
    );
}
