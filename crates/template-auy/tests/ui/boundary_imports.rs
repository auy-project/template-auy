use template_auy::{Principal, Request, Response, Router, Session};

fn main() {
    let _ = (
        core::mem::size_of::<Request>(),
        core::mem::size_of::<Response>(),
        core::mem::size_of::<Session>(),
        core::mem::size_of::<Principal>(),
        core::mem::size_of::<Router>(),
    );
}
