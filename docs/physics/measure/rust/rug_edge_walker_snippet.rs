// In robots-gym walker.rs, test holds_a_mug_while_it_walks (hands clone), after the mug is spawned: RUG_M=0.015
// lays four 3 m rugs whose edges are 0.6 m from the robot, which then walks 10 s across one edge and off the other.
1337-        ));
1338-        let mug = sim.world_mut().spawn(BodyTree(mug)).id();
1339:        if let Ok(t) = std::env::var("RUG_M") {
1340-            let t: f32 = t.parse().unwrap();
1341-            let base = sim.world().get::<Transform>(sim.world().resource::<Episode>().robot).map(|t| t.translation).unwrap_or_default();
1342-            let ahead: f32 = std::env::var("RUG_AHEAD").map_or(0.6, |v| v.parse().unwrap());
1343-            let fwd = palm(&sim).rotation * Vec3::Z;
1344-            println!("rug {t} m thick; robot at {base:?}; palm z axis {fwd:?}");
1345-            for (dx, dz) in [(ahead, 0.0), (-ahead, 0.0), (0.0, ahead), (0.0, -ahead)] {
1346-                let center = Vec3::new(base.x + dx + dx.signum() * 1.5, t / 2.0, base.z + dz + dz.signum() * 1.5);
1347-                let geom = GeomDef::new("rug", Shape::Box(Vec3::new(3.0, t, 3.0)), 0.0, parts::catalog().materials["abs"].clone());
1348-                sim.world_mut().spawn((engine::prelude::StaticGeom(geom), Transform::from_translation(center)));
1349-            }
1350-        }
1351-        let in_hand = |sim: &HeadlessSim| {
1352-            let at = sim.world().get::<Transform>(mug).unwrap().translation;
1353-            palm(sim).compute_affine().inverse().transform_point3(at)
