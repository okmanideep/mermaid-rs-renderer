fn main() {
    if let Err(err) = mermaid_rs_renderer::run() {
        if err
            .downcast_ref::<mermaid_rs_renderer::cli::CheckFailed>()
            .is_none()
        {
            eprintln!("error: {err}");
        }
        std::process::exit(1);
    }
}
