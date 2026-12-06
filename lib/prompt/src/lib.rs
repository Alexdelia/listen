mod answer;
#[cfg(test)]
mod answer_test;
mod check;
#[cfg(test)]
mod check_test;
mod confirm;
#[cfg(test)]
mod confirm_test;
mod line;
#[cfg(test)]
mod line_test;
mod press;
#[cfg(test)]
mod press_test;
mod terminal;
#[cfg(test)]
mod terminal_test;
#[cfg(any(test, feature = "test"))]
pub mod test_support;
mod yes_no;

pub use check::check;
pub use confirm::confirm;
pub use line::{line, parsed};
pub use press::{Choice, press};
pub use terminal::interactive;
pub use yes_no::{NO, YES, said};
