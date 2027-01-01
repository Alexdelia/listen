use console::{Style, StyledObject};

pub const YES: Style = Style::new().for_stderr().green();
pub const NO: Style = Style::new().for_stderr().red();

#[must_use = "the answer is only styled, nothing is printed"]
pub fn said(yes: bool) -> StyledObject<&'static str> {
	if yes {
		YES.apply_to("yes")
	} else {
		NO.apply_to("no")
	}
}
