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
    #[doc = "0x40 - HMAC start control register"]
    #[inline(always)]
    pub const fn set_start(self) -> SET_START {
        unsafe { <SET_START>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - HMAC parameter configuration register"]
    #[inline(always)]
    pub const fn set_para_purpose(self) -> SET_PARA_PURPOSE {
        unsafe { <SET_PARA_PURPOSE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - HMAC key configuration register"]
    #[inline(always)]
    pub const fn set_para_key(self) -> SET_PARA_KEY {
        unsafe { <SET_PARA_KEY>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - HMAC configuration completion register"]
    #[inline(always)]
    pub const fn set_para_finish(self) -> SET_PARA_FINISH {
        unsafe { <SET_PARA_FINISH>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - HMAC one message control register"]
    #[inline(always)]
    pub const fn set_message_one(self) -> SET_MESSAGE_ONE {
        unsafe { <SET_MESSAGE_ONE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - HMAC message continue register"]
    #[inline(always)]
    pub const fn set_message_ing(self) -> SET_MESSAGE_ING {
        unsafe { <SET_MESSAGE_ING>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - HMAC message end register"]
    #[inline(always)]
    pub const fn set_message_end(self) -> SET_MESSAGE_END {
        unsafe { <SET_MESSAGE_END>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - HMAC read result completion register"]
    #[inline(always)]
    pub const fn set_result_finish(self) -> SET_RESULT_FINISH {
        unsafe { <SET_RESULT_FINISH>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Invalidate JTAG result register"]
    #[inline(always)]
    pub const fn set_invalidate_jtag(self) -> SET_INVALIDATE_JTAG {
        unsafe { <SET_INVALIDATE_JTAG>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Invalidate digital signature result register"]
    #[inline(always)]
    pub const fn set_invalidate_ds(self) -> SET_INVALIDATE_DS {
        unsafe { <SET_INVALIDATE_DS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - The matching result between key and purpose user configured"]
    #[inline(always)]
    pub const fn query_error(self) -> QUERY_ERROR {
        unsafe { <QUERY_ERROR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - The busy state of HMAC module"]
    #[inline(always)]
    pub const fn query_busy(self) -> QUERY_BUSY {
        unsafe { <QUERY_BUSY>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x80..0xc0 - Message register %s"]
    #[inline(always)]
    pub const fn wr_message_(self, n: usize) -> WR_MESSAGE_ {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <WR_MESSAGE_>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xc0 - Message register %s"]
    #[inline(always)]
    pub fn wr_message__iter(self) -> crate::ArrayIter<WR_MESSAGE_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 16) }
    }
    #[doc = "0xc0..0xe0 - Hash result register %s"]
    #[inline(always)]
    pub const fn rd_result_(self, n: usize) -> RD_RESULT_ {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_RESULT_>::from_ptr(self.ptr.wrapping_add(192 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0xe0 - Hash result register %s"]
    #[inline(always)]
    pub fn rd_result__iter(self) -> crate::ArrayIter<RD_RESULT_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(192), 4, 8) }
    }
    #[doc = "0xf0 - Software padding register"]
    #[inline(always)]
    pub const fn set_message_pad(self) -> SET_MESSAGE_PAD {
        unsafe { <SET_MESSAGE_PAD>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - One block message register."]
    #[inline(always)]
    pub const fn one_block(self) -> ONE_BLOCK {
        unsafe { <ONE_BLOCK>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
}
#[doc = "HMAC start control register\n\nWrite-only, reset value `0`. Fields: [`W`](set_start::W)."]
pub type SET_START = crate::Reg<set_start::SET_START_SPEC>;
#[doc = "HMAC start control register"]
pub mod set_start;
#[doc = "HMAC parameter configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_purpose::W)."]
pub type SET_PARA_PURPOSE = crate::Reg<set_para_purpose::SET_PARA_PURPOSE_SPEC>;
#[doc = "HMAC parameter configuration register"]
pub mod set_para_purpose;
#[doc = "HMAC key configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_key::W)."]
pub type SET_PARA_KEY = crate::Reg<set_para_key::SET_PARA_KEY_SPEC>;
#[doc = "HMAC key configuration register"]
pub mod set_para_key;
#[doc = "HMAC configuration completion register\n\nWrite-only, reset value `0`. Fields: [`W`](set_para_finish::W)."]
pub type SET_PARA_FINISH = crate::Reg<set_para_finish::SET_PARA_FINISH_SPEC>;
#[doc = "HMAC configuration completion register"]
pub mod set_para_finish;
#[doc = "HMAC one message control register\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_one::W)."]
pub type SET_MESSAGE_ONE = crate::Reg<set_message_one::SET_MESSAGE_ONE_SPEC>;
#[doc = "HMAC one message control register"]
pub mod set_message_one;
#[doc = "HMAC message continue register\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_ing::W)."]
pub type SET_MESSAGE_ING = crate::Reg<set_message_ing::SET_MESSAGE_ING_SPEC>;
#[doc = "HMAC message continue register"]
pub mod set_message_ing;
#[doc = "HMAC message end register\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_end::W)."]
pub type SET_MESSAGE_END = crate::Reg<set_message_end::SET_MESSAGE_END_SPEC>;
#[doc = "HMAC message end register"]
pub mod set_message_end;
#[doc = "HMAC read result completion register\n\nWrite-only, reset value `0`. Fields: [`W`](set_result_finish::W)."]
pub type SET_RESULT_FINISH = crate::Reg<set_result_finish::SET_RESULT_FINISH_SPEC>;
#[doc = "HMAC read result completion register"]
pub mod set_result_finish;
#[doc = "Invalidate JTAG result register\n\nWrite-only, reset value `0`. Fields: [`W`](set_invalidate_jtag::W)."]
pub type SET_INVALIDATE_JTAG = crate::Reg<set_invalidate_jtag::SET_INVALIDATE_JTAG_SPEC>;
#[doc = "Invalidate JTAG result register"]
pub mod set_invalidate_jtag;
#[doc = "Invalidate digital signature result register\n\nWrite-only, reset value `0`. Fields: [`W`](set_invalidate_ds::W)."]
pub type SET_INVALIDATE_DS = crate::Reg<set_invalidate_ds::SET_INVALIDATE_DS_SPEC>;
#[doc = "Invalidate digital signature result register"]
pub mod set_invalidate_ds;
#[doc = "The matching result between key and purpose user configured\n\nRead-only, reset value `0`. Fields: [`R`](query_error::R)."]
pub type QUERY_ERROR = crate::Reg<query_error::QUERY_ERROR_SPEC>;
#[doc = "The matching result between key and purpose user configured"]
pub mod query_error;
#[doc = "The busy state of HMAC module\n\nRead-only, reset value `0`. Fields: [`R`](query_busy::R)."]
pub type QUERY_BUSY = crate::Reg<query_busy::QUERY_BUSY_SPEC>;
#[doc = "The busy state of HMAC module"]
pub mod query_busy;
#[doc = "Message register %s\n\nWrite-only, reset value `0`. Fields: [`W`](wr_message_::W)."]
pub type WR_MESSAGE_ = crate::Reg<wr_message_::WR_MESSAGE__SPEC>;
#[doc = "Message register %s"]
pub mod wr_message_;
#[doc = "Hash result register %s\n\nRead-only, reset value `0`. Fields: [`R`](rd_result_::R)."]
pub type RD_RESULT_ = crate::Reg<rd_result_::RD_RESULT__SPEC>;
#[doc = "Hash result register %s"]
pub mod rd_result_;
#[doc = "Software padding register\n\nWrite-only, reset value `0`. Fields: [`W`](set_message_pad::W)."]
pub type SET_MESSAGE_PAD = crate::Reg<set_message_pad::SET_MESSAGE_PAD_SPEC>;
#[doc = "Software padding register"]
pub mod set_message_pad;
#[doc = "One block message register.\n\nWrite-only, reset value `0`. Fields: [`W`](one_block::W)."]
pub type ONE_BLOCK = crate::Reg<one_block::ONE_BLOCK_SPEC>;
#[doc = "One block message register."]
pub mod one_block;
pub use crate::aes::{date, DATE};
