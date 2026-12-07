use chrono::TimeZone;

use super::*;

fn day(month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, month, day, 12, 0, 0)
        .single()
        .expect("the date should exist")
}

#[test]
fn bills_the_last_day_when_the_month_is_short() {
    let rule = monthly_rule(day(1, 31));

    assert!(rule.contains("BYSETPOS=-1"), "got {rule}");
}

#[test]
fn plans_the_renewal_after_the_last_one() {
    let remote = Remote {
        effect_date: day(1, 15),
        cancel_date: None,
    };

    let record = to_record(SubscriptionId::new("card--sub"), remote, day(3, 20));

    assert_eq!(record.next_billing_at, Some(day(4, 15)), "got {record:?}");
}
