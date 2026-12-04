mod dotenv;
#[cfg(test)]
mod dotenv_test;
mod value;
#[cfg(test)]
mod value_test;
mod var;
#[cfg(test)]
mod var_test;

pub(crate) use dotenv::{load, read};
pub(crate) use value::{enabled, enabled_unless_off, get, get_opt};
pub(crate) use var::Var;
