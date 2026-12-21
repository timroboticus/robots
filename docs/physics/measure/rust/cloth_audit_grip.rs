// Appended to engine src/cloth/tests.rs (cloth clone b07937c); uses its helpers.
// PINCH is a debug map added to solver.rs that sums normal_n per pad body.

#[test]
#[ignore]
fn audit_held_towel_creep() {
    let rail = Vec3::new(-0.5, 1.0, 0.0);
    let (mut app, towel) = laid(
        GarmentKind::HandTowel,
        Lay::Hung,
        Transform::from_translation(rail + Vec3::Y * 0.01)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        &[(Vec3::new(0.02, 0.02, 0.6), rail)],
    );
    let grip = rail + Vec3::new(0.0, -0.4, -0.15);
    let start = grip - Vec3::Z * 0.3;
    let tree = app.world_mut().spawn(BodyTree(hand(start))).id();
    app.update();
    let mut rig = Rig { tree, target: Vec3::ZERO, closed: false, velocity: Vec3::ZERO };
    for &(to, closed, seconds) in &[(grip, false, 1.5), (grip, true, 1.0), (grip - Vec3::Z * 0.7, true, 3.0)] {
        rig.target = to - start;
        rig.closed = closed;
        run(&mut app, &mut rig, seconds);
    }
    let hand_at = |app: &App| {
        let p = app.world().resource::<Physics>();
        Vec3::new(p.slide(tree, "x").unwrap().0, p.slide(tree, "y").unwrap().0, p.slide(tree, "hand").unwrap().0)
    };
    let rel0 = shape(&mut app, towel).center_of_mass() - hand_at(&app);
    for k in 1..=8 {
        let _ = k;
        run(&mut app, &mut rig, 0.5);
        let rel = shape(&mut app, towel).center_of_mass() - hand_at(&app);
        let sh = shape(&mut app, towel);
        let jaws = {
            let p = app.world().resource::<Physics>();
            (p.slide(tree, "left").unwrap().0, p.slide(tree, "right").unwrap().0)
        };
        let reach = JAW_OPEN_M - 0.005 + 0.001;
        println!("  jaws {:.4} {:.4} (stops at {reach:.4}); touching {}", jaws.0, -jaws.1, sh.touching.len());
        println!("HELD {} s: towel moved {:.1} mm down relative to the hand, asleep {}, com {:.3?} low {:.3?} hand {:.3?}", k as f32 * 0.5, (rel0.y - rel.y) * 1e3, sh.asleep, sh.center_of_mass(), sh.bounds().0, hand_at(&app) + start);
    }
}

#[test]
#[ignore]
fn audit_drift() {
    let kinds = [GarmentKind::BathTowel];
    for (kind, seed) in kinds.iter().flat_map(|k| (1..=3u64).map(move |s| (*k, s))) {
        let lay = Lay::Crumpled;
        let mut app = headless_app(0);
        room(&mut app);
        let g = app.world_mut().spawn((Garment::new(kind).laid(lay).seeded(seed), Transform::from_xyz(-0.8, 0.0, -0.8))).id();
        app.finish();
        app.cleanup();
        app.update();
        if std::env::var("CALM").is_err() {
            app.world_mut().resource_mut::<crate::weather::Weather>().wind_mps = Vec3::new(0.0, 0.0, 1e-4);
        }
        let c0 = shape(&mut app, g).center_of_mass();
        let mut line = format!("DRIFT {kind:?} seed {seed}:");
        for k in 1..=10 {
            let b = shape(&mut app, g).bounds();
            line += &format!(" <low {:.3} high {:.3}>", b.0.y, b.1.y);
            for _ in 0..12 {
                app.update();
            }
            let c = shape(&mut app, g).center_of_mass();
            line += &format!(" [{}s {:.0}mm{}]", 2 * k, (c - c0).length() * 1e3, if shape(&mut app, g).asleep { " zz" } else { "" });
        }
        println!("{line}");
    }
}

#[test]
#[ignore]
fn audit_rug() {
    for kind in [GarmentKind::TShirt, GarmentKind::HandTowel, GarmentKind::Sock, GarmentKind::Blanket] {
        for lay in [Lay::Flat, Lay::Crumpled] {
            let mut app = headless_app(0);
            room(&mut app);
            block(&mut app, Vec3::new(2.0, 0.005, 2.0), Vec3::new(-0.8, 0.0025, -0.8));
            let g = app.world_mut().spawn((Garment::new(kind).laid(lay).seeded(1), Transform::from_xyz(-0.8, 0.005, -0.8))).id();
            app.finish();
            app.cleanup();
            app.update();
            let low0 = shape(&mut app, g).bounds().0.y;
            app.world_mut().resource_mut::<crate::weather::Weather>().wind_mps = Vec3::new(0.0, 0.0, 1e-4);
            let mut lows = vec![];
            for _ in 0..5 {
                for _ in 0..120 {
                    app.update();
                }
                let s = shape(&mut app, g);
                let under = s.points.iter().filter(|p| p.y < 0.005).count();
                lows.push(format!("{:.4} ({under} under)", s.bounds().0.y));
            }
            println!("RUG {kind:?} {lay:?}: laid {low0:.4}; {}", lows.join(", "));
        }
    }
}

#[test]
#[ignore]
fn audit_hold_above_basket() {
    let rail = Vec3::new(-0.5, 1.0, 0.0);
    let (mut app, towel) = laid(
        GarmentKind::HandTowel,
        Lay::Hung,
        Transform::from_translation(rail + Vec3::Y * 0.01)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        &[(Vec3::new(0.02, 0.02, 0.6), rail)],
    );
    let grip = rail + Vec3::new(0.0, -0.4, -0.15);
    let start = grip - Vec3::Z * 0.3;
    let path = [
        (grip - Vec3::Z * 0.3, false, 1.5),
        (grip, false, 1.5),
        (grip, true, 1.0),
        (grip - Vec3::Z * 0.7, true, 3.0),
        (grip + Vec3::new(0.0, 0.4, -0.7), true, 2.0),
        (ABOVE_BASKET, true, 4.0),
    ];
    let tree = app.world_mut().spawn(BodyTree(hand(start))).id();
    app.update();
    let mut rig = Rig { tree, target: Vec3::ZERO, closed: false, velocity: Vec3::ZERO };
    for &(to, closed, seconds) in &path {
        rig.target = to - start;
        rig.closed = closed;
        run(&mut app, &mut rig, seconds);
    }
    let mut line = String::from("HOLD above the basket:");
    for k in 1..=10 {
        crate::cloth::solver::PINCH.lock().unwrap().clear();
        run(&mut app, &mut rig, 1.0);
        let steps = 960.0;
        let pinch: Vec<String> = crate::cloth::solver::PINCH.lock().unwrap().values().map(|(n, sq)| format!("{:.1} N ({:.1} squeezed)", n / steps, sq / steps)).collect();
        println!("  pinch per pad, mean over 1 s: {pinch:?}");
        let p = app.world().resource::<Physics>();
        let jaws = (p.slide(tree, "left").unwrap().0, -p.slide(tree, "right").unwrap().0);
        let hand = Vec3::new(p.slide(tree, "x").unwrap().0, p.slide(tree, "y").unwrap().0, p.slide(tree, "hand").unwrap().0) + start;
        let sh = shape(&mut app, towel);
        line += &format!(" [{k}s top {:.0} mm below the hand, jaws {:.1}/{:.1} mm]", (hand.y - sh.bounds().1.y) * 1e3, jaws.0 * 1e3, jaws.1 * 1e3);
    }
    println!("{line}");
}
