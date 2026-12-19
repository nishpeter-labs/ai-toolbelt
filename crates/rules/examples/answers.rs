//! Prints every answer the rules give, so a change to them can be compared with the last version.
use facts::{Band, Device, LocalTask, PRESETS, Runtime};
use rules::{
    apps::{ANY_BUDGET, Feature, Need, TASKS, USAGE, pick},
    local::{LENGTHS, Machine, SIZES, Want, gb, rank, unlock},
    words::money,
};

fn main() {
    for t in &TASKS {
        for usage in USAGE {
            for bits in 0..64u32 {
                for reports in [None, Some(1), Some(5)] {
                    for budget in [0.0, 7.0, 15.0, 20.0, 30.0, 100.0, 200.0, ANY_BUDGET] {
                        let extra: Vec<Feature> = Feature::ALL
                            .into_iter()
                            .enumerate()
                            .filter(|(i, _)| bits >> i & 1 == 1)
                            .map(|(_, f)| f)
                            .collect();
                        if reports.is_some() && !extra.contains(&Feature::Research) {
                            continue;
                        }
                        let need = Need {
                            task: t,
                            extra,
                            usage,
                            reports,
                        };
                        let p = pick(&need, budget);
                        let row = |r: &rules::apps::Row| {
                            format!(
                                "{}/{}/{}/{}/{}",
                                r.app.id,
                                r.plan.name,
                                r.miss.as_ref().map_or(String::new(), rules::apps::Miss::say),
                                r.upgrade.map_or("", |u| u.name.0),
                                r.cheaper.as_ref().map_or("", |c| c.0.name.0)
                            )
                        };
                        println!(
                            "{} {} {bits} {} {} | {} | {} | {}",
                            t.id,
                            usage.word(),
                            reports.unwrap_or(0),
                            if budget == ANY_BUDGET {
                                "any".into()
                            } else {
                                money(budget)
                            },
                            p.fit.iter().map(row).collect::<Vec<_>>().join(","),
                            p.close.iter().map(row).collect::<Vec<_>>().join(","),
                            p.start().map_or("none".into(), |s| s.why)
                        );
                    }
                }
            }
        }
    }
    let machines = Device::ALL
        .iter()
        .flat_map(|d| {
            SIZES.map(|s| Machine {
                device: *d,
                gb: s.into(),
                reserve: None,
                preset: None,
            })
        })
        .chain([Machine {
            device: Device::Mac,
            gb: 36.0,
            reserve: Some(4.5),
            preset: None,
        }])
        .chain(PRESETS.iter().map(|p| Machine {
            device: p.device,
            gb: p.gb,
            reserve: None,
            preset: Some(p),
        }));
    for pc in machines {
        for task in LocalTask::ALL {
            for ctx in LENGTHS {
                for runtime in [None].into_iter().chain(Runtime::ALL.iter().map(|r| Some(*r))) {
                    let want = Want {
                        task: *task,
                        ctx,
                        runtime,
                    };
                    let all: Vec<String> = rank(&pc, &want)
                        .iter()
                        .map(|v| {
                            format!(
                                "{}:{}:{}:{}:{}:{}",
                                v.model.id,
                                v.build.map_or("-", |b| b.id.0),
                                v.fit.label(),
                                v.range.map_or("-".into(), |r| format!("{}-{}", gb(r.0), gb(r.1))),
                                v.suits,
                                v.reason(&pc, &want)
                            )
                        })
                        .collect();
                    let next = unlock(&pc, &want).map_or("-".into(), |(n, m)| {
                        format!("{n} {}", m.iter().map(|m| m.id.0).collect::<Vec<_>>().join(","))
                    });
                    println!(
                        "{} {} {} {} {ctx} {} | {} | {next} | {}",
                        pc.device.word(),
                        gb(pc.gb),
                        pc.preset.map_or("", |p| p.id.0),
                        task.word(),
                        runtime.map_or("any", |r| r.word()),
                        gb(pc.usable()),
                        all.join(";")
                    );
                }
            }
        }
    }
    let _ = Band::None;
}
