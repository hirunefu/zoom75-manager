//! What the graphics card reports to Windows, as Task Manager shows it. The card maker's own library takes 20 MB of memory.
use std::{ptr::from_mut, time::Instant};
use windows::{
    Wdk::Graphics::Direct3D::{
        D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTERINFO, D3DKMT_CLOSEADAPTER, D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO, D3DKMT_QUERYSTATISTICS,
        D3DKMT_QUERYSTATISTICS_ADAPTER, D3DKMT_QUERYSTATISTICS_NODE, D3DKMT_QUERYSTATISTICS_QUERY_NODE, D3DKMT_SEGMENTSIZEINFO, D3DKMTCloseAdapter, D3DKMTEnumAdapters2,
        D3DKMTQueryAdapterInfo, D3DKMTQueryStatistics, KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_GETSEGMENTSIZE,
        KMTQUERYADAPTERINFOTYPE,
    },
    Win32::Foundation::LUID,
};

/// The card with the most memory of its own, which graphics built into a processor have little of.
pub struct Gpu {
    handle: u32,
    luid: LUID,
    /// How long each engine has run, in units of 100 ns, and when that was read.
    ran: (Instant, Vec<i64>),
}

impl Gpu {
    pub fn find() -> Option<Self> {
        let mut list = [D3DKMT_ADAPTERINFO::default(); 16];
        let mut all = D3DKMT_ENUMADAPTERS2 { NumAdapters: list.len() as u32, pAdapters: list.as_mut_ptr() };
        unsafe { D3DKMTEnumAdapters2(&mut all) }.ok().ok()?;
        let mut gpu = list[..all.NumAdapters as usize]
            .iter()
            .map(|a| Self { handle: a.hAdapter, luid: a.AdapterLuid, ran: (Instant::now(), Vec::new()) })
            // Adapters drawn in software have no temperature.
            .filter(|gpu| gpu.sensors().is_some_and(|(temperature, _)| temperature > 0))
            .max_by_key(Self::memory)?;
        gpu.load();
        Some(gpu)
    }

    fn memory(&self) -> u64 {
        let mut size = D3DKMT_SEGMENTSIZEINFO::default();
        self.ask(KMTQAITYPE_GETSEGMENTSIZE, &mut size).map_or(0, |()| size.DedicatedVideoMemorySize)
    }

    /// `answer` must be the structure that goes with `about`.
    fn ask<T>(&self, about: KMTQUERYADAPTERINFOTYPE, answer: &mut T) -> Option<()> {
        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.handle,
            Type: about,
            pPrivateDriverData: from_mut(answer).cast(),
            PrivateDriverDataSize: size_of::<T>() as u32,
        };
        unsafe { D3DKMTQueryAdapterInfo(&mut query) }.ok().ok()
    }

    /// Temperature in °C and fan speed in rpm.
    pub fn sensors(&self) -> Option<(u8, u16)> {
        let mut data = D3DKMT_ADAPTER_PERFDATA::default();
        self.ask(KMTQAITYPE_ADAPTERPERFDATA, &mut data)?;
        Some(((data.Temperature as f32 / 10.).round() as u8, data.FanRPM as u16))
    }

    /// How busy the busiest engine was since the last call, in percent.
    pub fn load(&mut self) -> Option<u8> {
        let ran = (Instant::now(), self.engines()?);
        let before = std::mem::replace(&mut self.ran, ran);
        let passed = (self.ran.0 - before.0).as_nanos() as i64 / 100;
        let most = self.ran.1.iter().zip(&before.1).map(|(now, then)| now - then).max()?;
        Some((most * 100).checked_div(passed)?.clamp(0, 100) as u8)
    }

    fn engines(&self) -> Option<Vec<i64>> {
        let ask = |mut query: D3DKMT_QUERYSTATISTICS| {
            query.AdapterLuid = self.luid;
            // Windows writes its answer into the question, whatever the binding says.
            unsafe { D3DKMTQueryStatistics(from_mut(&mut query)) }.ok().ok()?;
            Some(query.QueryResult)
        };
        let adapter = ask(D3DKMT_QUERYSTATISTICS { Type: D3DKMT_QUERYSTATISTICS_ADAPTER, ..Default::default() })?;
        let count = unsafe { adapter.AdapterInformation.NodeCount };
        (0..count)
            .map(|id| {
                let mut query = D3DKMT_QUERYSTATISTICS { Type: D3DKMT_QUERYSTATISTICS_NODE, ..Default::default() };
                query.Anonymous.QueryNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: id };
                ask(query).map(|r| unsafe { r.NodeInformation.GlobalInformation.RunningTime })
            })
            .collect()
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        let _ = unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: self.handle }) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "shows this PC's values, to compare with Task Manager"]
    fn shows_values() {
        let mut gpu = Gpu::find().expect("a graphics card with a temperature");
        for _ in 0..5 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            println!("{:?} {:?}", gpu.sensors(), gpu.load());
        }
    }
}
