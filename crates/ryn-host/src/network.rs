use ryn_api::ApiError;

pub fn net_fault(fault: ryn_http::NetFault) -> ryn_api::fault::Fault {
    use ryn_api::fault::Fault;
    match fault {
        ryn_http::NetFault::Lost => Fault::NetworkLost,
        ryn_http::NetFault::Slow => Fault::NetworkSlow,
        ryn_http::NetFault::NoName => Fault::NetworkOffline,
        ryn_http::NetFault::Portal => Fault::NetworkPortal,
    }
}

/// The kind is `Other`: the server answered the call, so a client keeps its connection.
pub fn web_fault_error(fault: ryn_http::NetFault) -> ApiError {
    ApiError::other(net_fault(fault).message())
}
