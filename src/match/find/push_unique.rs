pub(super) fn push_unique(list: &mut Vec<String>, item: String) {
	if !item.is_empty() && !list.contains(&item) {
		list.push(item);
	}
}
