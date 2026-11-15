trait Listener {
    type Io;
    type Addr;
}

struct Channel<L: Listener> {
    io: <L as Listener>::Io,
    remote_addr: <L as Listener>::Addr,
}

struct Socket;

impl Listener for Socket {
    type Io = ();
    type Addr = ();
}

type MakeIo = fn() -> <Socket as Listener>::Io;

fn project<L: Listener>(io: <L as Listener>::Io) -> <L as Listener>::Io {
    let projected: <L as Listener>::Io = io;
    projected
}

fn project_ref<'a, L: Listener>(io: &'a <L as Listener>::Io) -> &'a <L as Listener>::Io {
    io
}

fn projection_bound<L>()
where
    L: Listener,
    <L as Listener>::Io: Send,
{
}

const PAYLOAD_SIZE: usize = 3_000_000;

fn payload() {
    let body = "a".repeat(3_000_000);
    let grouped = 12_345_678;
    let repeated = 1__2_;
    let limits = 1_000..=3_000;
    let _ = (body, grouped, repeated, limits);
}
