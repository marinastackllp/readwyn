//! The faults of the network: the fault of the computer behind a request that stopped,
//! and the error of a web service that such a fault stopped (`docs/storage.md`, "Faults of
//! the computer").

use ryn_api::ApiError;

/// The fault of the computer of a fault of the network ([`ryn_http::NetFault`]). A name
/// that does not resolve means that the computer is not connected to the internet.
pub fn net_fault(fault: ryn_http::NetFault) -> ryn_api::fault::Fault {
    use ryn_api::fault::Fault;
    match fault {
        ryn_http::NetFault::Lost => Fault::NetworkLost,
        ryn_http::NetFault::Slow => Fault::NetworkSlow,
        ryn_http::NetFault::NoName => Fault::NetworkOffline,
        ryn_http::NetFault::Portal => Fault::NetworkPortal,
    }
}

/// The error of a web service (a metadata source, a reading service) that a fault of the
/// network stopped: the message of the fault ([`net_fault`]), with the kind
/// `ErrorKind::Other`. The server answered the call, so a client keeps its connection.
pub fn web_fault_error(fault: ryn_http::NetFault) -> ApiError {
    ApiError::other(net_fault(fault).message())
}
