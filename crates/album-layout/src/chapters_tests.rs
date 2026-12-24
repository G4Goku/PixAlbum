use super::*;

const MIN: i64 = 60 * 1000;
const HOUR: i64 = 60 * MIN;

/// `n` photos 20 s apart from `start`.
fn burst(start: i64, n: usize) -> Vec<Option<i64>> {
    (0..n).map(|i| Some(start + i as i64 * 20_000)).collect()
}

#[test]
fn photos_go_by_time_then_untimed_in_the_order_given() {
    let times = [Some(30), None, Some(10), None, Some(20)];
    assert_eq!(time_order(&times), vec![2, 4, 0, 1, 3]);
}

#[test]
fn large_gaps_split_a_day_into_its_events() {
    let mut times = burst(0, 40);
    times.extend(burst(2 * HOUR, 30));
    times.extend(burst(5 * HOUR, 50));
    let c = Chapters::split(&times);
    assert_eq!(c.ranges, vec![0..40, 40..70, 70..120]);
    assert_eq!(c.len(), 3);
    assert!(c.gaps.iter().all(|&g| g > HOUR));
}

#[test]
fn a_break_scales_with_the_shoot() {
    // Photos every 10 minutes: a 30-minute gap is ordinary here, not a new event.
    let mut times: Vec<Option<i64>> = (0..20).map(|i| Some(i * 10 * MIN)).collect();
    times.push(Some(19 * 10 * MIN + 30 * MIN));
    assert_eq!(Chapters::split(&times).len(), 1);
}

#[test]
fn small_chapters_join_the_nearer_neighbour() {
    let mut times = burst(0, 20);
    times.extend(burst(HOUR, 3)); // 3 photos, nearer to the first event
    times.extend(burst(4 * HOUR, 20));
    let c = Chapters::split(&times);
    assert_eq!(c.ranges, vec![0..23, 23..43]);
    assert_eq!(c.gaps.len(), 1);
}

#[test]
fn untimed_photos_join_the_last_chapter() {
    let mut times = burst(0, 10);
    times.extend(burst(3 * HOUR, 10));
    times.extend([None, None]);
    assert_eq!(Chapters::split(&times).ranges, vec![0..10, 10..22]);
    let untimed = Chapters::split(&[None, None, None]);
    assert_eq!((untimed.len(), untimed.ranges[0].clone()), (1, 0..3));
}

#[test]
fn a_requested_count_joins_chapters_across_the_smallest_gaps() {
    let mut times = burst(0, 10);
    times.extend(burst(HOUR, 10));
    times.extend(burst(5 * HOUR, 10));
    times.extend(burst(6 * HOUR + 30 * MIN, 10));
    let mut c = Chapters::split(&times);
    assert_eq!(c.len(), 4);
    c.at_most(2);
    assert_eq!(c.ranges, vec![0..20, 20..40]);
    c.at_most(0);
    assert_eq!((c.len(), c.ranges[0].clone()), (1, 0..40));
}

#[test]
fn spreads_follow_the_pacing_and_what_a_spread_holds() {
    assert_eq!(auto_spreads(&[10, 25], Density::Balanced, 12), vec![2, 5]);
    assert_eq!(auto_spreads(&[10, 25], Density::Airy, 12), vec![4, 10]);
    // Dense pacing would put 9 photos a spread; this style holds 4.
    assert_eq!(auto_spreads(&[18], Density::Dense, 4), vec![5]);
    assert_eq!(auto_spreads(&[1], Density::Dense, 12), vec![1]);
}

#[test]
fn shared_spreads_go_where_spreads_are_fullest() {
    assert_eq!(share_spreads(&[100, 50, 50], 4), vec![2, 1, 1]);
    assert_eq!(share_spreads(&[100, 50, 50], 8), vec![4, 2, 2]);
    assert_eq!(share_spreads(&[30, 10], 2), vec![1, 1]);
    assert_eq!(share_spreads(&[7, 7, 7], 4), vec![2, 1, 1]);
    let k = share_spreads(&[120, 40, 90, 150], 30);
    assert_eq!(k.iter().sum::<usize>(), 30);
    assert_eq!(k, vec![9, 3, 7, 11]);
}

#[test]
fn fitting_splits_at_the_largest_gaps_and_joins_at_the_smallest() {
    // Two events; inside the first, a 10-minute pause after photo 12.
    let mut times = burst(0, 12);
    times.extend(burst(12 * 20_000 + 10 * MIN, 18));
    times.extend(burst(3 * HOUR, 30));
    assert_eq!(Chapters::split(&times).len(), 2);
    let c = Chapters::fit(&times, 3);
    assert_eq!(c.ranges, vec![0..12, 12..30, 30..60]);
    assert_eq!(c.gaps.len(), 2);
    assert!(c.gaps[0] >= 10 * MIN && c.gaps[1] > HOUR);
    assert_eq!(Chapters::fit(&times, 1).ranges, vec![0..60]);
    // Parts keep 3 photos each: 7 photos make at most 2 chapters.
    let c = Chapters::fit(&burst(0, 7), 6);
    assert_eq!(c.len(), 2);
    assert!(c.ranges.iter().all(|r| r.len() >= 3));
    // Untimed photos are never split off by a gap.
    let untimed = vec![None; 9];
    assert_eq!(Chapters::fit(&untimed, 4).len(), 1);
}

#[test]
fn names_spread_from_the_first_plan_to_the_last() {
    assert_eq!(spaced(6, 6), vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(spaced(2, 6), vec![0, 5]);
    assert_eq!(spaced(3, 6), vec![0, 3, 5]);
    assert_eq!(spaced(1, 6), vec![0]);
    assert_eq!(spaced(4, 2), vec![0, 1, 1, 1]);
}
