mod consideration;
#[cfg(test)]
mod consideration_test;
mod failure;
#[cfg(test)]
mod failure_test;
mod label;
#[cfg(test)]
mod label_test;
mod near;
#[cfg(test)]
mod near_test;
mod proceed;
#[cfg(test)]
mod proceed_test;
mod reader;
mod render;
#[cfg(test)]
mod render_test;
mod settle;
#[cfg(test)]
mod settle_test;
mod shared_write;
#[cfg(test)]
mod shared_write_test;
mod show;
#[cfg(test)]
mod show_test;
#[cfg(test)]
mod test_support;

pub(super) use consideration::consider;
