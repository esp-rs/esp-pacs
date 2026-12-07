#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x40 - Process control register 0."]
    #[inline(always)]
    pub const fn set_start(self) -> SET_START {
        unsafe { <SET_START>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Configure purpose."]
    #[inline(always)]
    pub const fn set_para_purpose(self) -> SET_PARA_PURPOSE {
        unsafe { <SET_PARA_PURPOSE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Configure key."]
    #[inline(always)]
    pub const fn set_para_key(self) -> SET_PARA_KEY {
        unsafe { <SET_PARA_KEY>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Finish initial configuration."]
    #[inline(always)]
    pub const fn set_para_finish(self) -> SET_PARA_FINISH {
        unsafe { <SET_PARA_FINISH>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Process control register 1."]
    #[inline(always)]
    pub const fn set_message_one(self) -> SET_MESSAGE_ONE {
        unsafe { <SET_MESSAGE_ONE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Process control register 2."]
    #[inline(always)]
    pub const fn set_message_ing(self) -> SET_MESSAGE_ING {
        unsafe { <SET_MESSAGE_ING>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Process control register 3."]
    #[inline(always)]
    pub const fn set_message_end(self) -> SET_MESSAGE_END {
        unsafe { <SET_MESSAGE_END>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Process control register 4."]
    #[inline(always)]
    pub const fn set_result_finish(self) -> SET_RESULT_FINISH {
        unsafe { <SET_RESULT_FINISH>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Invalidate register 0."]
    #[inline(always)]
    pub const fn set_invalidate_jtag(self) -> SET_INVALIDATE_JTAG {
        unsafe { <SET_INVALIDATE_JTAG>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Invalidate register 1."]
    #[inline(always)]
    pub const fn set_invalidate_ds(self) -> SET_INVALIDATE_DS {
        unsafe { <SET_INVALIDATE_DS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Error register."]
    #[inline(always)]
    pub const fn query_error(self) -> QUERY_ERROR {
        unsafe { <QUERY_ERROR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Busy register."]
    #[inline(always)]
    pub const fn query_busy(self) -> QUERY_BUSY {
        unsafe { <QUERY_BUSY>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x80..0xc0 - Message block memory."]
    #[inline(always)]
    pub const fn wr_message_mem(self, n: usize) -> WR_MESSAGE_MEM {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <WR_MESSAGE_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xc0 - Message block memory."]
    #[inline(always)]
    pub fn wr_message_mem_iter(self) -> crate::ArrayIter<WR_MESSAGE_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 16) }
    }
    #[doc = "0xc0..0xe0 - Result from upstream."]
    #[inline(always)]
    pub const fn rd_result_mem(self, n: usize) -> RD_RESULT_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_RESULT_MEM>::from_ptr(self.ptr.wrapping_add(192 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0xe0 - Result from upstream."]
    #[inline(always)]
    pub fn rd_result_mem_iter(self) -> crate::ArrayIter<RD_RESULT_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(192), 4, 8) }
    }
    #[doc = "0xf0 - Process control register 5."]
    #[inline(always)]
    pub const fn set_message_pad(self) -> SET_MESSAGE_PAD {
        unsafe { <SET_MESSAGE_PAD>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - Process control register 6."]
    #[inline(always)]
    pub const fn one_block(self) -> ONE_BLOCK {
        unsafe { <ONE_BLOCK>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Jtag register 0."]
    #[inline(always)]
    pub const fn soft_jtag_ctrl(self) -> SOFT_JTAG_CTRL {
        unsafe { <SOFT_JTAG_CTRL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Jtag register 1."]
    #[inline(always)]
    pub const fn wr_jtag(self) -> WR_JTAG {
        unsafe { <WR_JTAG>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x1fc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Process control register 0.\n\nWrite-only, reset value `0`. Fields: [`W`](set_start::W)."]
pub type SET_START = crate::Reg<set_start::SET_START_SPEC>;
#[doc = "Process control register 0."]
pub mod set_start;
#[doc = "Configure purpose.\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_purpose::W)."]
pub type SET_PARA_PURPOSE = crate::Reg<set_para_purpose::SET_PARA_PURPOSE_SPEC>;
#[doc = "Configure purpose."]
pub mod set_para_purpose;
#[doc = "Configure key.\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_key::W)."]
pub type SET_PARA_KEY = crate::Reg<set_para_key::SET_PARA_KEY_SPEC>;
#[doc = "Configure key."]
pub mod set_para_key;
#[doc = "Finish initial configuration.\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_finish::W)."]
pub type SET_PARA_FINISH = crate::Reg<set_para_finish::SET_PARA_FINISH_SPEC>;
#[doc = "Finish initial configuration."]
pub mod set_para_finish;
#[doc = "Process control register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_one::W)."]
pub type SET_MESSAGE_ONE = crate::Reg<set_message_one::SET_MESSAGE_ONE_SPEC>;
#[doc = "Process control register 1."]
pub mod set_message_one;
#[doc = "Process control register 2.\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_ing::W)."]
pub type SET_MESSAGE_ING = crate::Reg<set_message_ing::SET_MESSAGE_ING_SPEC>;
#[doc = "Process control register 2."]
pub mod set_message_ing;
#[doc = "Process control register 3.\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_end::W)."]
pub type SET_MESSAGE_END = crate::Reg<set_message_end::SET_MESSAGE_END_SPEC>;
#[doc = "Process control register 3."]
pub mod set_message_end;
#[doc = "Process control register 4.\n\nWrite-only, reset value `0`. Fields: [`W`](set_result_finish::W)."]
pub type SET_RESULT_FINISH = crate::Reg<set_result_finish::SET_RESULT_FINISH_SPEC>;
#[doc = "Process control register 4."]
pub mod set_result_finish;
#[doc = "Invalidate register 0.\n\nWrite-only, reset value `0`. Fields: [`W`](set_invalidate_jtag::W)."]
pub type SET_INVALIDATE_JTAG = crate::Reg<set_invalidate_jtag::SET_INVALIDATE_JTAG_SPEC>;
#[doc = "Invalidate register 0."]
pub mod set_invalidate_jtag;
#[doc = "Invalidate register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](set_invalidate_ds::W)."]
pub type SET_INVALIDATE_DS = crate::Reg<set_invalidate_ds::SET_INVALIDATE_DS_SPEC>;
#[doc = "Invalidate register 1."]
pub mod set_invalidate_ds;
#[doc = "Error register.\n\nRead-only, reset value `0`. Fields: [`R`](query_error::R)."]
pub type QUERY_ERROR = crate::Reg<query_error::QUERY_ERROR_SPEC>;
#[doc = "Error register."]
pub mod query_error;
#[doc = "Busy register.\n\nRead-only, reset value `0`. Fields: [`R`](query_busy::R)."]
pub type QUERY_BUSY = crate::Reg<query_busy::QUERY_BUSY_SPEC>;
#[doc = "Busy register."]
pub mod query_busy;
#[doc = "Message block memory.\n\nRead-write, reset value `0`. Fields: [`R`](wr_message_mem::R), [`W`](wr_message_mem::W)."]
pub type WR_MESSAGE_MEM = crate::Reg<wr_message_mem::WR_MESSAGE_MEM_SPEC>;
#[doc = "Message block memory."]
pub mod wr_message_mem;
#[doc = "Result from upstream.\n\nRead-write, reset value `0`. Fields: [`R`](rd_result_mem::R), [`W`](rd_result_mem::W)."]
pub type RD_RESULT_MEM = crate::Reg<rd_result_mem::RD_RESULT_MEM_SPEC>;
#[doc = "Result from upstream."]
pub mod rd_result_mem;
#[doc = "Process control register 5.\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_pad::W)."]
pub type SET_MESSAGE_PAD = crate::Reg<set_message_pad::SET_MESSAGE_PAD_SPEC>;
#[doc = "Process control register 5."]
pub mod set_message_pad;
#[doc = "Process control register 6.\n\nWrite-only, reset value `0`. Fields: [`W`](one_block::W)."]
pub type ONE_BLOCK = crate::Reg<one_block::ONE_BLOCK_SPEC>;
#[doc = "Process control register 6."]
pub mod one_block;
#[doc = "Jtag register 0.\n\nWrite-only, reset value `0`. Fields: [`W`](soft_jtag_ctrl::W)."]
pub type SOFT_JTAG_CTRL = crate::Reg<soft_jtag_ctrl::SOFT_JTAG_CTRL_SPEC>;
#[doc = "Jtag register 0."]
pub mod soft_jtag_ctrl;
#[doc = "Jtag register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](wr_jtag::W)."]
pub type WR_JTAG = crate::Reg<wr_jtag::WR_JTAG_SPEC>;
#[doc = "Jtag register 1."]
pub mod wr_jtag;
pub use crate::dma::{date, DATE};
