use std::collections::{HashMap, HashSet};

const SEPARATOR: &str = "---";

const FAMILY_SPECIFIC: [((&str, &str), &str); 2] = [
	(("Electronic", "Hardcore"), "hardcore techno"),
	(("Rock", "Hardcore"), "hardcore punk"),
];

const FAMILY_GENRE: [(&str, &[&str]); 4] = [
	("Children's", &["children's music"]),
	("Funk / Soul", &["funk", "soul"]),
	("Folk, World, & Country", &["folk", "country"]),
	("Brass & Military", &["brass band"]),
];

const SYNONYM: [(&str, &str); 52] = [
	("drum n bass", "drum and bass"),
	("rhythm & blues", "r&b"),
	("rock & roll", "rock and roll"),
	("psy-trance", "psytrance"),
	("hi nrg", "hi-nrg"),
	("nu-disco", "nu disco"),
	("darkwave", "dark wave"),
	("minimal", "minimal techno"),
	("acid", "acid house"),
	("prog rock", "progressive rock"),
	("post rock", "post-rock"),
	("brit pop", "britpop"),
	("goth rock", "gothic rock"),
	("thrash", "thrash metal"),
	("italodance", "italo dance"),
	("bossanova", "bossa nova"),
	("fusion", "jazz fusion"),
	("rnb/swing", "new jack swing"),
	("gangsta", "gangsta rap"),
	("conscious", "conscious hip hop"),
	("jazzy hip-hop", "jazz rap"),
	("bubblegum", "bubblegum pop"),
	("bop", "bebop"),
	("post bop", "post-bop"),
	("soul-jazz", "soul jazz"),
	("space-age", "space age pop"),
	("acoustic", "acoustic rock"),
	("doo wop", "doo-wop"),
	("modern", "modern classical"),
	("contemporary", "contemporary classical"),
	("modern electric blues", "electric blues"),
	("boogie woogie", "boogie-woogie"),
	("ndw", "neue deutsche welle"),
	("power violence", "powerviolence"),
	("horror rock", "horror punk"),
	("ethereal", "ethereal wave"),
	("avantgarde", "avant-garde"),
	("afro-cuban", "afro-cuban jazz"),
	("son", "son cubano"),
	("bollywood", "filmi"),
	("beat", "beat music"),
	("crust", "crust punk"),
	("tribal", "tribal house"),
	("future jazz", "nu jazz"),
	("berlin-school", "berlin school"),
	("hip-house", "hip house"),
	("ghetto", "ghetto house"),
	("screw", "chopped and screwed"),
	("gogo", "go-go"),
	("p.funk", "p-funk"),
	("favela funk", "funk carioca"),
	("hardcore hip-hop", "hardcore hip hop"),
];

pub(super) fn genres(
	scores: &HashMap<String, f32>,
	vocabulary: &HashSet<String>,
) -> HashMap<String, f32> {
	let mut genres = HashMap::<String, f32>::new();

	scores
		.iter()
		.filter_map(|(label, &score)| {
			label
				.split_once(SEPARATOR)
				.map(|(family, style)| (family, style, score))
		})
		.for_each(|(family, style, score)| {
			family_genres(family)
				.into_iter()
				.chain([style_genre(family, style)])
				.filter(|name| vocabulary.contains(name))
				.for_each(|name| keep_best(&mut genres, name, score));
		});

	genres
}

fn keep_best(genres: &mut HashMap<String, f32>, name: String, score: f32) {
	let kept = genres.entry(name).or_insert(score);
	*kept = kept.max(score);
}

fn style_genre(family: &str, style: &str) -> String {
	let named = FAMILY_SPECIFIC
		.iter()
		.find(|&&((specific_family, specific_style), _)| {
			specific_family == family && specific_style == style
		})
		.map_or_else(|| style.trim().to_lowercase(), |&(_, name)| name.to_owned());

	SYNONYM
		.iter()
		.find(|&&(synonym, _)| synonym == named)
		.map_or(named, |&(_, genre)| genre.to_owned())
}

fn family_genres(family: &str) -> Vec<String> {
	FAMILY_GENRE
		.iter()
		.find(|&&(named_family, _)| named_family == family)
		.map_or_else(
			|| vec![family.trim().to_lowercase()],
			|&(_, genre_list)| genre_list.iter().map(|&genre| genre.to_owned()).collect(),
		)
}
