//! The application's side: the servers heard, and answered.

#[cfg(unix)]
use std::fs;
use std::io::{self, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{Listener, ListenerOptions, Stream};
use larissa_mcp::{Answer, Question, Refusal, Unanswered};

use super::Address;
use super::lines::{self, Broken, NotSaid};
use crate::ports::models::{Heard, Reply, Said};

/// How long is waited after a server that could not be let in: the system is
/// short of something, and would say so again at once.
const BEFORE_THE_NEXT: Duration = Duration::from_millis(200);

#[derive(Debug)]
pub enum NotListening {
    /// Another application listens there.
    Taken,
    Failed(io::Error),
}

/// The application's side. Dropped, it is heard no more and the address is free.
pub struct Listening {
    address: Address,
    door: Arc<Door>,
    letting_in: Option<JoinHandle<()>>,
}

/// What every conversation shares.
struct Door {
    hears: Box<dyn Fn(Heard) + Send + Sync>,
    is_closed: AtomicBool,
    longest_message: usize,
    streams: Mutex<Vec<Weak<Stream>>>,
}

/// Hears the servers at that address. `hears` is called from threads of this
/// module, and may keep a [`Reply`] for as long as it wants.
pub fn listen(
    at: &Address,
    hears: impl Fn(Heard) + Send + Sync + 'static,
) -> Result<Listening, NotListening> {
    let held = Held::at(at)?;
    let door = Arc::new(Door {
        hears: Box::new(hears),
        is_closed: AtomicBool::new(false),
        longest_message: at.longest_message,
        streams: Mutex::default(),
    });
    let letting_in = thread::Builder::new()
        .spawn({
            let door = door.clone();
            move || let_in(&held, &door)
        })
        .map_err(NotListening::Failed)?;
    Ok(Listening {
        address: at.clone(),
        door,
        letting_in: Some(letting_in),
    })
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.door.is_closed.store(true, Ordering::SeqCst);
        let streams = self.door.streams.lock();
        for stream in streams.iter().flat_map(|streams| streams.iter()) {
            if let Some(stream) = stream.upgrade() {
                lines::end(&stream);
            }
        }
        drop(streams);
        // Waiting for a server, the thread is woken by one more.
        let woken = self.address.name().and_then(Stream::connect);
        if let (Ok(_), Some(letting_in)) = (woken, self.letting_in.take()) {
            let _ = letting_in.join();
        }
    }
}

/// The address held: the listener goes first, then the lock.
struct Held {
    listener: Listener,
    #[cfg(unix)]
    _lock: fs::File,
}

impl Held {
    /// The lock says whether an application is there, since the system lets go
    /// of it however that one ended: a socket nobody holds was left by a crash.
    #[cfg(unix)]
    fn at(address: &Address) -> Result<Self, NotListening> {
        folder_of_one_s_own(&address.folder).map_err(NotListening::Failed)?;
        let lock = fs::File::create(address.folder.join("lock")).map_err(NotListening::Failed)?;
        lock.try_lock().map_err(|refused| match refused {
            fs::TryLockError::WouldBlock => NotListening::Taken,
            fs::TryLockError::Error(error) => NotListening::Failed(error),
        })?;
        match fs::remove_file(address.socket()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(NotListening::Failed(error));
            }
            _ => {}
        }
        let listener = address
            .name()
            .and_then(|name| ListenerOptions::new().name(name).create_sync())
            .map_err(NotListening::Failed)?;
        Ok(Self {
            listener,
            _lock: lock,
        })
    }

    /// The first to make a pipe has its name to itself, and gives it back
    /// however it ends.
    #[cfg(windows)]
    fn at(address: &Address) -> Result<Self, NotListening> {
        use interprocess::os::windows::local_socket::ListenerOptionsExt as _;
        use interprocess::os::windows::security_descriptor::SecurityDescriptor;

        // All of it to the owner, and nothing to anybody else: left alone, a
        // pipe is read by everyone.
        const OWNER_ALONE: &widestring::U16CStr = widestring::u16cstr!("D:P(A;;GA;;;OW)");
        let listener = SecurityDescriptor::deserialize(OWNER_ALONE)
            .and_then(|alone| Ok((alone, address.name()?)))
            .and_then(|(alone, name)| {
                let options = ListenerOptions::new().name(name);
                options.security_descriptor(alone).create_sync()
            })
            .map_err(|error| match error.kind() {
                io::ErrorKind::PermissionDenied => NotListening::Taken,
                _ => NotListening::Failed(error),
            })?;
        Ok(Self { listener })
    }
}

/// Closed to the others, whether it was there already or not.
#[cfg(unix)]
fn folder_of_one_s_own(folder: &std::path::Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};

    if let Some(above) = folder.parent() {
        fs::create_dir_all(above)?;
    }
    match fs::DirBuilder::new().mode(0o700).create(folder) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700))
}

fn let_in(held: &Held, door: &Arc<Door>) {
    for server in 1.. {
        let come = held.listener.accept();
        if door.is_closed.load(Ordering::SeqCst) {
            return;
        }
        match come {
            Ok(stream) => {
                let door = door.clone();
                // With no thread to be had, that server is let go of.
                let _ = thread::Builder::new().spawn(move || converse(server, stream, &door));
            }
            Err(_) => thread::sleep(BEFORE_THE_NEXT),
        }
    }
}

/// Says one answer after the other. The conversation ends when one cannot be
/// said: a server that would wait for it learns that it does not come.
fn answer(stream: &Stream, to_say: mpsc::Receiver<Answer>, longest: usize) {
    for answer in to_say {
        let instead = match lines::said(stream, &answer, longest) {
            Ok(()) => continue,
            Err(NotSaid::Broken(_)) => break,
            Err(NotSaid::TooLong) => Unanswered::AnswerTooLong,
            Err(NotSaid::Unwritable) => Unanswered::AnswerNotWritten,
        };
        let refused = Answer::from(Refusal::from(instead));
        if lines::said(stream, &refused, longest).is_err() {
            break;
        }
    }
    lines::end(stream);
}

/// Hears one server to its end. What it is answered is written by a thread of
/// its own: a server slow to read holds nobody.
fn converse(server: u64, stream: Stream, door: &Door) {
    let stream = Arc::new(stream);
    door.keep(&stream);
    let (answers, to_say) = mpsc::channel::<Answer>();
    let (written, longest) = (stream.clone(), door.longest_message);
    let writing = thread::Builder::new().spawn(move || answer(&written, to_say, longest));
    if writing.is_err() {
        return lines::end(&stream);
    }
    // Whether a `Do` waits for its answer, which alone is called off.
    let awaited = Arc::new(AtomicBool::new(false));
    let mut asked = BufReader::new(&*stream);
    let mut was_heard = false;
    loop {
        let said = match lines::next(&mut asked, longest) {
            Err(Broken::Gone | Broken::Unreadable) => break,
            Ok(Question::CallOff) if awaited.swap(false, Ordering::SeqCst) => Said::CalledOff,
            Ok(Question::CallOff) => continue,
            Ok(question) => {
                let is_a_command = matches!(question, Question::Do { .. });
                awaited.store(is_a_command, Ordering::SeqCst);
                let (awaited, answers) = (awaited.clone(), answers.clone());
                let reply = Reply::by(move |answer| {
                    awaited.store(false, Ordering::SeqCst);
                    let _ = answers.send(answer);
                });
                Said::Asked(question, reply)
            }
        };
        if !door.tells(server, said) {
            break;
        }
        was_heard = true;
    }
    lines::end(&stream);
    if was_heard {
        door.tells(server, Said::Gone);
    }
}

impl Door {
    fn keep(&self, stream: &Arc<Stream>) {
        if let Ok(mut streams) = self.streams.lock() {
            streams.retain(|stream| stream.strong_count() > 0);
            streams.push(Arc::downgrade(stream));
        }
        // Closed before it was kept, nothing else would end it.
        if self.is_closed.load(Ordering::SeqCst) {
            lines::end(stream);
        }
    }

    /// Whether anybody still listens.
    fn tells(&self, server: u64, said: Said) -> bool {
        let is_open = !self.is_closed.load(Ordering::SeqCst);
        if is_open {
            (self.hears)(Heard { server, said });
        }
        is_open
    }
}
