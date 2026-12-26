use super::*;

impl Engine {
    /// Wrong-way detection from heading vs the spline tangent.
    pub(crate) fn update_wrong_way(&mut self, dt: f32) {
        if std::env::var("NFS4_WRONG_WAY").is_ok() {
            self.wrong_way = true;
            self.wrong_way_timer = 2.0;
            return;
        }
        let (Some(sp), Some(car)) = (&self.spline, &self.car) else {
            return;
        };
        let i = sp.nearest_index(car.pos);
        let tangent = sp.pts.get(i).map(|p| p.2).unwrap_or_default();
        let heading = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let along = heading.dot(tangent);
        if along < -0.25 && car.speed > 3.0 {
            self.wrong_way_timer += dt;
        } else {
            self.wrong_way_timer = 0.0;
        }
        self.wrong_way = self.wrong_way_timer > 1.2;
    }

    pub(crate) fn update_rivals(&mut self, dt: f32) {
        let Some(sp) = self.spline.clone() else {
            return;
        };
        let player_s = self
            .car
            .as_ref()
            .map(|c| sp.arc[sp.nearest_index(c.pos)])
            .unwrap_or(0.0);
        let player_speed = self.car.as_ref().map(|c| c.speed).unwrap_or(0.0);
        if let Some(cop) = self.police.as_mut() {
            let total = sp.total();
            let target_speed = self
                .car
                .as_ref()
                .map(|c| c.speed + 8.0)
                .unwrap_or(50.0)
                .clamp(20.0, 95.0);
            cop.speed += (target_speed - cop.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            cop.s = (cop.s + cop.speed * dt) % total;
            let (p, right, f) = sp.sample(cop.s);
            cop.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_ref() {
                let lateral = (car.pos - p).dot(right);
                let want = (lateral.signum() * 1.75).clamp(-3.5, 3.5);
                cop.lane += (want - cop.lane) * (1.0 - (-3.0 * dt).exp());
            }
            self.police_pos = p + right * cop.lane;
            if let (Some(state), Some(id)) = (self.audio.clone(), self.siren_voice) {
                let car = self.car.as_ref().map(|c| c.pos).unwrap_or(glam::Vec3::ZERO);
                let d = (self.police_pos - car).length();
                let gain = (1.0 - d / 70.0).clamp(0.0, 0.55);
                let lateral = (car - self.police_pos).dot(right).signum() * 0.5;
                if let Ok(mut guard) = state.lock() {
                    guard.set_voice(id, 1.0, gain);
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = lateral.clamp(-1.0, 1.0);
                    }
                }
            }
        }
        for r in &mut self.traffic {
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_mut() {
                let d = glam::Vec2::new(p.x - car.pos.x, p.z - car.pos.z).length();
                if d < 12.0 {
                    // Steer away from the player into the far lane.
                    let lateral = (car.pos - p).dot(right);
                    let away = if lateral >= 0.0 { -1.0 } else { 1.0 };
                    r.lane += (away * 2.6 - r.lane) * (1.0 - (-2.0 * dt).exp());
                }
                if d < 6.0
                    && obb_overlap(
                        car.pos,
                        car.yaw,
                        p + right * r.lane,
                        f.x.atan2(f.z),
                        2.2,
                        0.9,
                    )
                {
                    r.s -= 1.5 * dt;
                    r.speed = r.speed.min(car.speed.max(6.0)) * 0.96;
                    car.speed *= 0.985;
                }
            }
        }
        // Traffic spacing: rear car yields to the one ahead in the same lane.
        for i in 0..self.traffic.len() {
            for j in 0..self.traffic.len() {
                if i == j {
                    continue;
                }
                let (si, sj) = (self.traffic[i].s, self.traffic[j].s);
                let (li, lj) = (self.traffic[i].lane, self.traffic[j].lane);
                if (li - lj).abs() < 1.2 && (sj - si).rem_euclid(sp.total()) < 8.0 {
                    self.traffic[i].speed *= 0.995;
                }
            }
        }
        for r in &mut self.rivals {
            let rel = (r.s - player_s).rem_euclid(sp.total());
            // Rubber band: rivals behind speed up, those far ahead ease off.
            let target =
                player_speed + (60.0 - rel).clamp(-12.0, 12.0) * 0.6 + self.rival_difficulty_bonus;
            r.speed += (target - r.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            r.speed = r.speed.clamp(20.0, 95.0);
            let prev_s = r.s;
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            // sub_52B400 applies the lap-tick update to *every* racer: a wrap of
            // the racer's arc increments its lap, pushes sim_tick-lap_start_tick
            // into racer+568 and resets racer+560. Previously rival laps were
            // never counted (progress wrapped back to 0 after one lap).
            if lap_wrapped(prev_s, r.s, sp.total()) {
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(r.lap_start_tick) as u32;
                r.lap_times_ticks.push(lap_ticks);
                r.lap_start_tick = now_tick;
                r.laps += 1;
                if r.laps >= self.race.laps {
                    r.finished = true;
                }
            }
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            // Basic contact: if the rival overlaps the player, back off and
            // steer around instead of driving through the car.
            if let Some(car) = self.car.as_mut() {
                let rpos = p + right * r.lane;
                let d = glam::Vec2::new(rpos.x - car.pos.x, rpos.z - car.pos.z).length();
                if d < 6.0 && obb_overlap(car.pos, car.yaw, rpos, f.x.atan2(f.z), 2.2, 0.9) {
                    r.s -= (2.4 - d) * 0.8;
                    let side = if r.lane >= 0.0 { 1.0 } else { -1.0 };
                    let mag = (r.lane.abs() + 0.15).clamp(1.0, 3.2);
                    r.lane = side * mag;
                    r.speed = r.speed.min(car.speed.max(5.0)) * 0.94;
                    car.speed *= 0.97;
                }
            }
        }
    }

    pub(crate) fn update_drive(&mut self, dt: f32, input: &Input) {
        if self.race.finished {
            if let Some(car) = self.car.as_mut() {
                car.speed *= (1.0 - 1.5 * dt).max(0.0);
            }
            return;
        }
        let (Some(car), Some(spline)) = (self.car.as_mut(), self.spline.as_ref()) else {
            return;
        };
        let mut dt = dt;
        let mut throttle = input.forward.max(0.0);
        let brake = (-input.forward).max(0.0);
        let mut steer = input.strafe;
        if self.autodrive {
            dt = 1.0 / 60.0;
            throttle = 1.0;
            // Chase a point ahead on the centreline: steering controller.
            let idx = spline.nearest_index(car.pos);
            let target = spline.ahead(idx, 12);
            let desired = (target - car.pos).normalize_or_zero();
            let desired_yaw = desired.x.atan2(desired.z);
            let mut diff = desired_yaw - car.yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            steer = (diff * 2.0).clamp(-1.0, 1.0) + self.steer_bias;
        }
        car.s += car.speed * dt;

        if let Some(spec) = &car.spec {
            let first = spec.first_gear();
            let last = spec.last_gear();
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            if car.rpm > 6800.0 && car.gear < last {
                car.gear += 1;
            } else if car.rpm < 2200.0 && car.gear > first {
                car.gear -= 1;
            }
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            let torque = spec.torque_at(car.rpm) * throttle;
            let force =
                torque * spec.ratio(car.gear) * spec.final_gear * spec.efficiency_at(car.gear)
                    / 0.32;
            let accel = force / spec.mass.max(1.0) - brake * spec.max_brake - car.speed * 0.04;
            car.speed = (car.speed + accel * dt).clamp(0.0, spec.max_velocity.max(20.0));
        } else {
            car.speed += (throttle * 11.0 - brake * 18.0) * dt;
            car.speed -= car.speed * 0.55 * dt;
            car.speed = car.speed.clamp(0.0, 75.0);
            car.rpm = 900.0 + car.speed * 60.0;
        }

        // Planar velocity with lateral tyre grip (simple slip model): the
        // engine pushes along the heading, lateral velocity decays with grip.
        let mut forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        let mut v = glam::Vec3::new(car.vx, 0.0, car.vz);
        let mut vf = v.dot(forward);
        let mut vl = v.dot(right);
        let max_speed = car.spec.as_ref().map(|s| s.max_velocity).unwrap_or(75.0);
        let steer_angle = steer.clamp(-1.0, 1.0) * 0.45;
        let yaw_rate = vf / 2.35 * steer_angle.tan();
        car.yaw += yaw_rate * dt;
        forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        vf += (car.speed - vf) * (1.0 - (-6.0 * dt).exp());
        // Tyre slip angle: alpha = atan(v_lat / v_fwd); lateral force is
        // proportional to alpha and saturates at the grip limit, which yields
        // understeer/oversteer instead of a simple damping term.
        let alpha = vl.atan2(vf.abs().max(2.0));
        car.slip = alpha;
        car.slip_ratio = longitudinal_slip(car.speed, throttle, max_speed);
        if alpha.abs() > 0.12 && car.speed > 8.0 {
            let right_off = glam::Vec3::new(forward.z, 0.0, -forward.x);
            for side in [-0.75, 0.75] {
                self.skid_marks.push((
                    car.pos - forward * 1.6 + right_off * side,
                    right_off,
                    forward,
                    self.race.time,
                ));
            }
            while self.skid_marks.len() > 600 {
                self.skid_marks.remove(0);
            }
        }
        let max_lat_accel = 8.5;
        let lat_accel = (-alpha * 13.0).clamp(-max_lat_accel, max_lat_accel);
        vl += lat_accel * dt;
        // Sliding scrubs forward speed.
        vf -= alpha.abs() * vf * 0.35 * dt;
        // Body attitude: roll from lateral acceleration, pitch from
        // longitudinal acceleration (visual only for now).
        let target_roll = (-lat_accel * 0.0045).clamp(-0.06, 0.06);
        // Longitudinal acceleration: brake dive / throttle squat.
        let accel = ((car.speed - car.prev_speed) / dt.max(1e-4)).clamp(-30.0, 30.0);
        car.prev_speed = car.speed;
        let target_pitch = (-accel * 0.0035).clamp(-0.05, 0.05);
        car.roll += (target_roll - car.roll) * (1.0 - (-8.0 * dt).exp());
        car.pitch += (target_pitch - car.pitch) * (1.0 - (-8.0 * dt).exp());
        v = forward * vf + right * vl;
        car.vx = v.x;
        car.vz = v.z;
        car.speed = vf.max(0.0);
        car.pos += v * dt;
        // Follow the road elevation only (free planar motion otherwise).
        let road = spline.nearest(car.pos);
        car.pos.y = road.y + 0.62;

        // Suspension: excite the spring with the road's vertical curvature so
        // crests/dips bob the body slightly.
        let s_now = spline.nearest_index(car.pos);
        let y0 = spline.pts[s_now].0.y;
        let plus = spline.ahead(s_now, 2).y;
        let minus = spline.pts[s_now.saturating_sub(2)].0.y;
        let curvature = (plus + minus - 2.0 * y0) * 0.02;
        let target = (curvature * car.speed).clamp(-0.06, 0.06);
        spring_step(&mut car.y_off, &mut car.y_vel, target, dt);

        let wall_hits_before = self.wall_hits;
        // Track boundary: clamp to the VRoad walls and scrub speed on contact.
        let idx = spline.nearest_index(car.pos);
        if let (Some((refp, right_v, _)), Some((lw, rw))) =
            (spline.pts.get(idx), spline.walls.get(idx))
        {
            let lat = (car.pos - *refp).dot(*right_v);
            let limit = if lat < 0.0 { *lw } else { *rw } - 0.95;
            if lat.abs() > limit {
                let clamped = *refp + *right_v * lat.signum() * limit;
                car.pos.x = clamped.x;
                car.pos.z = clamped.z;
                let lateral = car.vx * right_v.x + car.vz * right_v.z;
                car.vx -= right_v.x * lateral * 0.9;
                car.vz -= right_v.z * lateral * 0.9;
                car.speed *= 0.82;
                self.wall_hits += 1;
            }
        }

        // Impact one-shot when the wall clamp triggered this frame.
        if self.wall_hits > wall_hits_before && self.impact_cooldown <= 0.0 {
            self.impact_cooldown = 0.25;
            self.impact_triggers += 1;
            log::debug!("impact sfx: speed {:.1} m/s", car.speed);
            if let Some(state) = self.audio.clone() {
                let listener = nfs4_audio::spatial::Listener::new(
                    self.camera.position.to_array(),
                    self.camera.forward().to_array(),
                    self.camera.right().to_array(),
                );
                let (dist, pan) = nfs4_audio::spatial::spatial_gain_pan(
                    &listener,
                    car.pos.to_array(),
                    2.0,
                    200.0,
                );
                if let Ok(mut guard) = state.lock() {
                    guard.play_once("impact", impact_gain(car.speed) * dist.max(0.25), pan);
                }
            }
        }

        // Presets follow the camera1..4 lists: None, Bumper, Low, Heli, ...
        let (dist, height) = match self.camera_mode {
            1 => (0.4, 0.9),  // bumper cam
            2 => (3.0, 1.0),  // low cam
            3 => (11.0, 5.5), // heli cam
            4 => (7.0, 2.1),
            5 => (9.0, 2.7),
            6 => (12.0, 3.5),
            _ => (6.0, 1.9), // default chase (None)
        };
        self.camera.position = car.pos - forward * dist + glam::Vec3::Y * height;
        self.camera.yaw = forward.x.atan2(-forward.z);

        self.camera.pitch = -0.05;
        self.demo_speed_kmh = car.speed * 3.6;

        // Engine sound: crossfade adjacent rpm slots, pitch follows rpm.
        self.impact_cooldown = (self.impact_cooldown - dt).max(0.0);
        let slip = car.slip;
        let speed = car.speed;
        if let Some(state) = self.audio.clone() {
            let rpm = (car.rpm + car.slip_ratio * 1200.0).max(800.0);
            let (slot, g0, g1) = engine_slot_mix(rpm, self.engine_slots);
            let rate = (rpm / 4000.0).clamp(0.55, 2.4);
            let load = if self.engine_sound_on {
                (0.3 + 0.4 * (car.speed / 60.0).clamp(0.0, 1.0))
                    * self.sfx_scale
                    * self.audio_engine_scale
            } else {
                0.0
            };
            if let Ok(mut guard) = state.lock() {
                for (i, id) in self.engine_voices.iter().enumerate() {
                    let gain = if i == slot {
                        g0 * load
                    } else if i == slot + 1 {
                        g1 * load
                    } else {
                        0.0
                    };
                    guard.set_voice(*id, rate, gain);
                }
                if let Some(id) = self.skid_voice {
                    let g = skid_gain(slip, speed).max(car.slip_ratio * 0.35)
                        * self.sfx_scale
                        * self.audio_sfx_scale;
                    if g > 0.0 {
                        self.skid_triggers += 1;
                    }
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = (slip.signum() * 0.6).clamp(-1.0, 1.0);
                    }
                    guard.set_voice(id, 1.0, g);
                }
            }
        }

        // Lap / finish detection: a wrap of the player's arc triggers a lap.
        if let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) {
            let total = sp.total().max(1.0);
            let s = sp.arc[sp.nearest_index(car.pos)];
            if lap_wrapped(self.last_player_s, s, total) && self.race.lap <= self.race.laps {
                // sub_52B400: lap time = sim_tick - lap_start_tick (1/64 s ticks,
                // stored per lap at racer+568). Keep the exact tick value too.
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(self.race.lap_start_tick) as u32;
                self.race.lap_times_ticks.push(lap_ticks);
                self.race.lap_start_tick = now_tick;
                // sub_52B400: gap_to_leader_ticks (racer+564) = own lap tick
                // time − the leader's (rank 1) time for the same lap index.
                let lap_idx = self.race.lap_times_ticks.len() - 1;
                let total = sp.total().max(1.0);
                let player_prog = (self.race.lap - 1) as f32 * total + s;
                let mut leader_ticks = lap_ticks;
                let mut leader_prog = player_prog;
                for r in &self.rivals {
                    let prog = r.laps as f32 * total + r.s;
                    if prog > leader_prog {
                        leader_prog = prog;
                        leader_ticks = r.lap_times_ticks.get(lap_idx).copied().unwrap_or(lap_ticks);
                    }
                }
                self.race.gap_to_leader_ticks = lap_ticks as i32 - leader_ticks as i32;
                self.race.lap += 1;
                let lap_time = lap_ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
                self.race.best = Some(self.race.best.map_or(lap_time, |b| b.min(lap_time)));
                self.race.lap_start = self.race.time;
                if self.race.lap > self.race.laps {
                    self.race.finished = true;
                }
            }
            self.last_player_s = s;
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        if self.captured_freeze {
            return;
        }
        // Playable-demo front end: title / menus / loading / pause / results
        // own the frame and freeze the race simulation. Only `Racing` falls
        // through to the normal engine below.
        if let Some(fe) = self.frontend.as_mut() {
            if fe.screen.blocks_simulation() {
                fe.tick(dt);
                return;
            }
            fe.tick(dt);
        }
        // P2: advance the fixed 64 Hz simulation tick (retail dword_853B5C)
        // and drive the race clock / countdown from whole ticks. A frame may
        // contain 0, 1 or more ticks; the remainder stays in the accumulator.
        let ticks = self.sim_clock.advance(dt);
        let sim_dt = ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
        // A deferred camera placement: the track is not loaded when the config is
        // parsed, so a scan request is stored and applied on the first update.
        if let Some(arc) = self.pending_cam_arc.take() {
            if let Some(sp) = self.spline.clone() {
                let total = sp.total();
                let (p, _, f) = sp.sample(arc.rem_euclid(total));
                self.camera.position = p + glam::Vec3::Y * 1.2;
                self.camera.yaw = f.x.atan2(-f.z);
                self.camera.pitch = 0.0;
                log::info!(
                    "cam arc {} -> [{:.2},{:.2},{:.2},{:.4},0.0,{}]",
                    arc,
                    self.camera.position.x,
                    self.camera.position.y,
                    self.camera.position.z,
                    self.camera.yaw,
                    self.camera.fov_y.to_degrees()
                );
            }
        }
        self.apply_car_dist();
        if let Some((list, choice)) = self.pending_menu_choice.take() {
            self.apply_menu_choice(&list, choice);
        }
        if let Some((link, value)) = self.pending_slider.take() {
            self.apply_slider(&link, value);
        }
        if self.menu_active() {
            return;
        }
        if self.race.countdown > 0.0 {
            self.race.countdown -= sim_dt;
            if self.race.countdown <= 0.0 {
                self.race.countdown = 0.0;
                self.race.go_timer = 0.7;
                // GO tick: the current lap starts counting from here (sub_52B400
                // racer+560 = sim tick at the lap boundary; at the grid = start_tick).
                let go_tick = self.sim_clock.ticks();
                self.race.lap_start_tick = go_tick;
                for r in &mut self.rivals {
                    r.lap_start_tick = go_tick;
                }
                log::info!("race start");
            }
            return;
        }
        if self.race.go_timer > 0.0 {
            self.race.go_timer -= sim_dt;
        }
        if self.ghost_active && !self.drive_mode {
            self.ghost_t += sim_dt;
            self.race.time += sim_dt;
            if let Some((pos, cam_yaw, car_yaw)) = self.ghost_sample() {
                if let Some(car) = self.car.as_mut() {
                    car.pos = pos;
                    car.yaw = car_yaw;
                    car.speed = 0.0;
                }
                let fwd = glam::Vec3::new(cam_yaw.sin(), 0.0, -cam_yaw.cos());
                let (dist, height) = match self.camera_mode {
                    1 => (0.4, 0.9),
                    2 => (3.0, 1.0),
                    3 => (11.0, 5.5),
                    4 => (7.0, 2.1),
                    5 => (9.0, 2.7),
                    6 => (12.0, 3.5),
                    _ => (6.0, 1.9),
                };
                self.camera.position = pos - fwd * dist + glam::Vec3::Y * height;
                self.camera.yaw = cam_yaw;
                self.camera.pitch = -0.05;
            }
            return;
        }
        // Static reference shots freeze the clock so the HUD's race time matches the
        // authored value instead of drifting by one frame per rendered frame.
        if !self.clock_frozen {
            self.race.time += sim_dt;
        }
        if self.drive_mode {
            self.update_drive(dt, input);
            self.update_wrong_way(dt);
            self.update_rivals(dt);
            self.apply_tunnel_reverb();
            self.frontend_check_finish();
            return;
        }
        let speed = if input.boost { 120.0 } else { 25.0 };
        self.camera
            .move_local(input.forward, input.strafe, input.up, dt * speed);
        self.camera.look(input.yaw, input.pitch);
    }
}
