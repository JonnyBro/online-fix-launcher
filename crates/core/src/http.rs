use std::time::Duration;

pub(crate) fn client() -> Result<reqwest::Client, String> {
	reqwest::Client::builder()
		.user_agent(concat!("onlinefix-launcher/", env!("CARGO_PKG_VERSION")))
		.connect_timeout(Duration::from_secs(20))
		.read_timeout(Duration::from_secs(60))
		.build()
		.map_err(|e| e.to_string())
}

/// The host couldn't be reached at all: no route, a timeout, or the
/// connection cut during the handshake, which is how blocked sites look.
pub(crate) fn unreachable(error: &reqwest::Error) -> bool {
	if error.is_connect() || error.is_timeout() {
		return true;
	}
	let mut source = std::error::Error::source(error);
	while let Some(e) = source {
		if let Some(io) = e.downcast_ref::<std::io::Error>()
			&& matches!(
				io.kind(),
				std::io::ErrorKind::ConnectionReset
					| std::io::ErrorKind::ConnectionAborted
					| std::io::ErrorKind::UnexpectedEof
			) {
			return true;
		}
		source = e.source();
	}
	false
}
