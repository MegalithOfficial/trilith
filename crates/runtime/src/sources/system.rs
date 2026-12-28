//! Readings of this computer. Each blocks for a moment at most.

use crate::bindings::trilith::widget::data::{
    Battery, Disk, Graphics, Memory, Network, Processor, Server,
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, HashMap},
    ffi::CString,
    fs,
    mem::MaybeUninit,
    time::Instant,
};

fn number(path: &str) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

#[derive(Default)]
pub struct ProcessorMeter {
    busy: u64,
    total: u64,
}

impl ProcessorMeter {
    pub fn read(&mut self) -> Result<Processor> {
        let stat = fs::read_to_string("/proc/stat")?;
        let times: Vec<u64> = stat
            .lines()
            .next()
            .context("/proc/stat is empty")?
            .split_whitespace()
            .skip(1)
            .take(8)
            .filter_map(|value| value.parse().ok())
            .collect();
        ensure!(times.len() == 8, "/proc/stat looks different here");
        let total: u64 = times.iter().sum();
        let busy = total - times[3] - times[4];
        let (busy_now, total_now) = (
            busy.saturating_sub(self.busy),
            total.saturating_sub(self.total),
        );
        (self.busy, self.total) = (busy, total);
        Ok(Processor {
            load: busy_now as f32 / total_now.max(1) as f32,
            celsius: celsius(),
            megahertz: number("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
                .map(|kilohertz| (kilohertz / 1000) as u32),
        })
    }
}

fn celsius() -> Option<f32> {
    fs::read_dir("/sys/class/hwmon")
        .ok()?
        .flatten()
        .find_map(|entry| {
            let path = entry.path();
            let name = fs::read_to_string(path.join("name")).ok()?;
            ["coretemp", "k10temp", "zenpower"]
                .contains(&name.trim())
                .then(|| number(path.join("temp1_input").to_str()?))
                .flatten()
                .map(|value| value as f32 / 1000.)
        })
}

pub fn memory() -> Result<Memory> {
    let text = fs::read_to_string("/proc/meminfo")?;
    let values: HashMap<&str, u64> = text
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            Some((
                name,
                rest.split_whitespace().next()?.parse::<u64>().ok()? * 1024,
            ))
        })
        .collect();
    let value = |name| values.get(name).copied().unwrap_or(0);
    Ok(Memory {
        used: value("MemTotal").saturating_sub(value("MemAvailable")),
        total: value("MemTotal"),
        swap_used: value("SwapTotal").saturating_sub(value("SwapFree")),
        swap_total: value("SwapTotal"),
    })
}

#[derive(Default)]
pub struct NetworkMeter(Option<(Instant, u64, u64)>);

impl NetworkMeter {
    pub fn read(&mut self) -> Result<Network> {
        let (mut down, mut up) = (0, 0);
        for line in fs::read_to_string("/proc/net/dev")?.lines().skip(2) {
            let Some((name, values)) = line.split_once(':') else {
                continue;
            };
            // Only real devices, or traffic in containers and VPNs counts twice.
            if !fs::exists(format!("/sys/class/net/{}/device", name.trim())).unwrap_or(false) {
                continue;
            }
            let values: Vec<u64> = values
                .split_whitespace()
                .filter_map(|value| value.parse().ok())
                .collect();
            down += values.first().copied().unwrap_or(0);
            up += values.get(8).copied().unwrap_or(0);
        }
        let now = Instant::now();
        let before = self.0.replace((now, down, up));
        Ok(
            before.map_or(Network { down: 0, up: 0 }, |(then, old_down, old_up)| {
                let seconds = (now - then).as_secs_f64().max(0.001);
                let rate = |new: u64, old: u64| (new.saturating_sub(old) as f64 / seconds) as u64;
                Network {
                    down: rate(down, old_down),
                    up: rate(up, old_up),
                }
            }),
        )
    }
}

pub fn disk(path: &str) -> Result<Disk> {
    let name = CString::new(path)?;
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `name` ends with a zero byte and `stat` is large enough.
    let result = unsafe { libc::statvfs(name.as_ptr(), stat.as_mut_ptr()) };
    ensure!(result == 0, "there is no folder at {path}");
    // SAFETY: statvfs filled it in, as it returned 0.
    let stat = unsafe { stat.assume_init() };
    Ok(Disk {
        free: stat.f_bavail * stat.f_frsize,
        total: stat.f_blocks * stat.f_frsize,
    })
}

pub fn battery() -> Result<Option<Battery>> {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return Ok(None);
    };
    Ok(entries.flatten().find_map(|entry| {
        let read = |name| fs::read_to_string(entry.path().join(name)).ok();
        // Mice and headsets report a battery too, with the scope "Device".
        if read("type")?.trim() != "Battery" || read("scope").is_some_and(|s| s.trim() == "Device")
        {
            return None;
        }
        Some(Battery {
            level: read("capacity")?.trim().parse::<f32>().ok()? / 100.,
            charging: read("status")?.trim() != "Discharging",
        })
    }))
}

#[derive(Default)]
pub struct GraphicsMeter(Option<nvml_wrapper::Nvml>);

impl GraphicsMeter {
    pub fn read(&mut self) -> Result<Graphics> {
        use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
        if self.0.is_none() {
            self.0 = nvml_wrapper::Nvml::init().ok();
        }
        if let Some(nvml) = &self.0 {
            let device = nvml.device_by_index(0)?;
            let memory = device.memory_info()?;
            return Ok(Graphics {
                load: device.utilization_rates()?.gpu as f32 / 100.,
                memory_used: memory.used,
                memory_total: memory.total,
                celsius: device
                    .temperature(TemperatureSensor::Gpu)
                    .ok()
                    .map(|celsius| celsius as f32),
            });
        }
        // AMD reports the same through sysfs.
        (0..4)
            .find_map(|card| {
                let read = |name| number(&format!("/sys/class/drm/card{card}/device/{name}"));
                Some(Graphics {
                    load: read("gpu_busy_percent")? as f32 / 100.,
                    memory_used: read("mem_info_vram_used")?,
                    memory_total: read("mem_info_vram_total")?,
                    celsius: None,
                })
            })
            .context("no graphics card that reports its load")
    }
}

/// Programs of this user that listen on a port.
pub fn servers() -> Result<Vec<Server>> {
    let mut ports = HashMap::new();
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        for line in fs::read_to_string(table)
            .unwrap_or_default()
            .lines()
            .skip(1)
        {
            let fields: Vec<&str> = line.split_whitespace().collect();
            // 0A is LISTEN.
            if fields.len() > 9
                && fields[3] == "0A"
                && let Some((_, port)) = fields[1].rsplit_once(':')
                && let Ok(port) = u16::from_str_radix(port, 16)
            {
                ports.insert(fields[9].to_owned(), port);
            }
        }
    }
    let mut servers = BTreeMap::new();
    for process in fs::read_dir("/proc")?.flatten() {
        let path = process.path();
        // Fails for other users' processes, which is what we want.
        let Ok(files) = fs::read_dir(path.join("fd")) else {
            continue;
        };
        for file in files.flatten() {
            let Ok(target) = fs::read_link(file.path()) else {
                continue;
            };
            if let Some(port) = target
                .to_str()
                .and_then(|target| target.strip_prefix("socket:[")?.strip_suffix(']'))
                .and_then(|inode| ports.get(inode))
            {
                let read = |name| fs::read_to_string(path.join(name)).unwrap_or_default();
                let pages = read("statm")
                    .split_whitespace()
                    .nth(1)
                    .and_then(|pages| pages.parse::<u64>().ok())
                    .unwrap_or(0);
                servers.entry(*port).or_insert(Server {
                    port: *port,
                    program: read("comm").trim().to_owned(),
                    memory: pages * 4096,
                });
            }
        }
    }
    Ok(servers.into_values().collect())
}
