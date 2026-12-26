use holodeck_rust::director::{DirectorState, DirectorStyle};
use holodeck_rust::games::PokerGame;
use holodeck_rust::gauge::{Gauge, GaugeStatus};
use holodeck_rust::holodeck::{ActiveProgram, HolodeckProgram};
use holodeck_rust::room::RoomGraph;

#[test]
fn low_is_bad_when_red_is_below_yellow() {
    let mut g = Gauge::new("fleet_health", "%", 60.0, 40.0);
    g.update(100.0);
    assert_eq!(g.status(), GaugeStatus::Green);
    g.update(50.0);
    assert_eq!(g.status(), GaugeStatus::Yellow);
    g.update(0.0);
    assert_eq!(g.status(), GaugeStatus::Red);
}

#[test]
fn non_finite_is_never_normal() {
    for (y, r) in [(70.0, 90.0), (60.0, 40.0)] {
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut g = Gauge::new("x", "", y, r);
            g.update(v);
            assert_eq!(g.status(), GaugeStatus::Red, "{v}");
        }
    }
}

#[test]
fn gauge_without_a_reading_says_so() {
    let mut ship = RoomGraph::new();
    ship.build_default_ship();
    let look = ship.get_room("navigation").unwrap().look();
    assert!(look.contains("no reading"), "{look}");
    assert!(!look.contains("CRITICAL"), "{look}");
    let g = &mut ship.get_room_mut("navigation").unwrap().gauges;
    let c = g.get_mut("commanded").unwrap();
    c.update(0.0);
    assert_eq!(c.status(), GaugeStatus::Green);
}

#[test]
fn steady_readings_have_no_jitter() {
    let mut g = Gauge::new("x", "", 70.0, 90.0);
    for _ in 0..3 {
        g.update(50.0);
    }
    assert_eq!(g.jitter(), 0.0);
    assert_eq!(g.trend(), 0.0);
}

#[test]
fn adjust_rejects_non_finite() {
    let mut p = ActiveProgram::new(HolodeckProgram::catalog().remove(0));
    for v in [f64::NAN, f64::INFINITY] {
        p.adjust("reactor_temp", v);
        assert_eq!(p.gauge_values["reactor_temp"], 65.0);
    }
    let mut d = DirectorState::new(DirectorStyle::Teacher);
    assert!(d.parse_response("SPIKE reactor_temp nan", 1).is_none());
}

#[test]
fn run_with_critical_readings_is_not_complete() {
    let mut p = ActiveProgram::new(HolodeckProgram::catalog().remove(0));
    p.tick = 49;
    p.gauge_values.insert("reactor_temp".into(), 119.0);
    let out = p.tick().join("\n");
    assert!(!out.contains("PROGRAM COMPLETE"), "{out}");
}

fn hand() -> String {
    let mut g = PokerGame::new();
    g.join("a");
    g.join("b");
    g.deal();
    g.flop();
    g.turn();
    g.river();
    g.show_table().split('|').next().unwrap().to_string()
}

#[test]
fn deals_differ_and_the_table_can_deal_again() {
    assert!(
        (0..4)
            .map(|_| hand())
            .collect::<std::collections::HashSet<_>>()
            .len()
            > 1
    );
    let mut g = PokerGame::new();
    g.join("a");
    g.join("b");
    for _ in 0..30 {
        assert!(g.deal().contains("Cards dealt"));
        g.flop();
        g.turn();
        g.river();
        g.deal(); // ends the hand
    }
    g.deal();
    g.bet("a", u32::MAX);
    g.bet("a", u32::MAX);
}
