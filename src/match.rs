mod declare;
#[cfg(test)]
mod declare_test;
mod declared;
#[cfg(test)]
mod declared_test;
mod duration;
mod find;
mod is_song;
mod keep;
mod link;
#[cfg(test)]
mod link_test;
mod linked;
#[cfg(test)]
mod linked_test;
mod no_link;
mod outcome;
mod output;
mod record;
mod redirect;
#[cfg(test)]
mod redirect_test;
mod run;
mod upgrade;
mod verify;

pub(crate) use declare::declare;
pub(crate) use is_song::is_song;
pub(crate) use run::run;
