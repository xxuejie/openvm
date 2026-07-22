use crate::{arch::VmExecState, system::memory::online::GuestMemory};

pub mod metered;
pub mod metered_cost;
mod preflight;
mod pure;

pub use metered::{
    ctx::{MeteredCtx, MeteredCtxInputs},
    segment_ctx::{Segment, SegmentationLimits},
};
pub use metered_cost::MeteredCostCtx;
pub use preflight::PreflightCtx;
pub use pure::ExecutionCtx;

/// Per-instruction context passed to profiling hooks.
/// `memory` is a raw pointer to the guest memory, valid only during the
/// hook call. Read registers/memory on demand via
/// `unsafe { (*memory).read::<u8, 4>(addr_space, offset) }`.
#[derive(Clone, Copy)]
pub struct InstructionInfo {
    pub pc: u32,
    pub memory: *const GuestMemory,
}

pub trait ExecutionCtxTrait: Sized {
    fn on_memory_operation(&mut self, address_space: u32, ptr: u32, size: u32);

    fn should_suspend<F>(exec_state: &mut VmExecState<F, GuestMemory, Self>) -> bool;

    fn on_terminate<F>(_exec_state: &mut VmExecState<F, GuestMemory, Self>) {}

    /// Called after each instruction executes. Default is no-op; override
    /// in ExecutionCtx to support per-instruction profiling hooks.
    #[inline(always)]
    fn on_instruction(&mut self, _info: InstructionInfo) {}
}

pub trait MeteredExecutionCtxTrait: ExecutionCtxTrait {
    fn on_height_change(&mut self, chip_idx: usize, height_delta: u32);
}
