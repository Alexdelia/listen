use const_format::formatcp;

use super::super::attraction;

pub(super) const RANKED: &str = formatcp!(
	"
with usual_library as (
	select median(recording)::float as recording from user_stat
),
vote as (
	select
		ul.recording_id,
		c.island,
		c.weight as cohort_weight,
		c.liked_seed,
		{weight}(ul.plays, s.center, s.low, s.high) as attraction,
		sqrt(greatest(s.recording, 1) / u.recording) as breadth
	from user_listen ul
	cross join usual_library u
	join user_stat s using (user_id)
	join cohort c on c.user_id = ul.user_id
),
backing as (
	select
		recording_id,
		island,
		sum(cohort_weight * attraction / breadth) as weight,
		count(*) filter (where attraction > 0) as backer,
		sum(least(sqrt(liked_seed), ?)) filter (where attraction > 0) as reach
	from vote
	group by 1, 2
),
eligible as (
	select b.recording_id, b.island, b.weight, b.backer, r.mbid, l.listener, l.plays
	from backing b
	join recording r using (recording_id)
	join recording_listener l using (recording_id)
	where b.reach >= ?
		and b.weight > 0
		and not exists (select 1 from declared d where d.mbid::uuid = r.mbid)
		and not exists (
			select 1 from recording_artist ra
			semi join known_artist k on k.artist_mbid = ra.artist_mbid
			where ra.recording_id = b.recording_id
		)
),
scored as (
	select e.island, e.recording_id, e.mbid, e.backer, e.listener, e.plays,
		e.weight / pow(greatest(e.listener, 1), ?) as score
	from eligible e
),
per_artist as (
	select s.*,
		row_number() over (partition by ra.artist_mbid order by s.score desc, s.mbid) as rank
	from scored s
	join recording_artist ra using (recording_id)
),
best_of_artist as (
	select island, mbid, backer, listener, plays, score
	from per_artist
	group by all
	having max(rank) = 1
),
ranked as (
	select *, row_number() over (partition by island order by score desc, mbid) as position
	from best_of_artist
)
select island::bigint, mbid::varchar, score::float, backer::bigint, listener::bigint, plays::bigint
from ranked
where position <= ?
order by island, position
",
	weight = attraction::WEIGHT
);
