mod bash;
mod c;
mod golang;
mod javascript;
mod php;
mod python;
mod react;
mod rust;
mod typescript;

pub use bash::bash;
pub use c::c;
pub use golang::golang;
pub use javascript::javascript;
pub use php::php;
pub use python::{django, python};
pub use react::react;
pub use rust::rust;
pub use typescript::typescript;
