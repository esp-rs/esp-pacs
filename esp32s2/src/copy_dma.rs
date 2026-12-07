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
    #[doc = "0x00 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Link descriptor address and control"]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Transmit descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Receive descriptor address when EOF occurs"]
    #[inline(always)]
    pub const fn in_eof_des_addr(self) -> IN_EOF_DES_ADDR {
        unsafe { <IN_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Transmit descriptor address before the last transmit descriptor"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Address of current receive descriptor"]
    #[inline(always)]
    pub const fn inlink_dscr(self) -> INLINK_DSCR {
        unsafe { <INLINK_DSCR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Address of last receive descriptor"]
    #[inline(always)]
    pub const fn inlink_dscr_bf0(self) -> INLINK_DSCR_BF0 {
        unsafe { <INLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x30 - Address of current transmit descriptor"]
    #[inline(always)]
    pub const fn outlink_dscr(self) -> OUTLINK_DSCR {
        unsafe { <OUTLINK_DSCR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Address of last transmit descriptor"]
    #[inline(always)]
    pub const fn outlink_dscr_bf0(self) -> OUTLINK_DSCR_BF0 {
        unsafe { <OUTLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3c - Copy DMA configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Status register of receiving data"]
    #[inline(always)]
    pub const fn in_st(self) -> IN_ST {
        unsafe { <IN_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Status register of transmitting data"]
    #[inline(always)]
    pub const fn out_st(self) -> OUT_ST {
        unsafe { <OUT_ST>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0xfc - Copy DMA version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Raw interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod out_link;
#[doc = "Link descriptor address and control\n\nRead-write, reset value `0`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "Link descriptor address and control"]
pub mod in_link;
#[doc = "Copy DMA configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Copy DMA configuration register"]
pub mod conf;
#[doc = "Transmit descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Transmit descriptor address when EOF occurs"]
pub mod out_eof_des_addr;
#[doc = "Receive descriptor address when EOF occurs\n\nRead-only, reset value `0`. Fields: [`R`](in_eof_des_addr::R)."]
pub type IN_EOF_DES_ADDR = crate::Reg<in_eof_des_addr::IN_EOF_DES_ADDR_SPEC>;
#[doc = "Receive descriptor address when EOF occurs"]
pub mod in_eof_des_addr;
#[doc = "Transmit descriptor address before the last transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "Transmit descriptor address before the last transmit descriptor"]
pub mod out_eof_bfr_des_addr;
#[doc = "Address of current receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr::R)."]
pub type INLINK_DSCR = crate::Reg<inlink_dscr::INLINK_DSCR_SPEC>;
#[doc = "Address of current receive descriptor"]
pub mod inlink_dscr;
#[doc = "Address of last receive descriptor\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr_bf0::R)."]
pub type INLINK_DSCR_BF0 = crate::Reg<inlink_dscr_bf0::INLINK_DSCR_BF0_SPEC>;
#[doc = "Address of last receive descriptor"]
pub mod inlink_dscr_bf0;
#[doc = "Address of current transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr::R)."]
pub type OUTLINK_DSCR = crate::Reg<outlink_dscr::OUTLINK_DSCR_SPEC>;
#[doc = "Address of current transmit descriptor"]
pub mod outlink_dscr;
#[doc = "Address of last transmit descriptor\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr_bf0::R)."]
pub type OUTLINK_DSCR_BF0 = crate::Reg<outlink_dscr_bf0::OUTLINK_DSCR_BF0_SPEC>;
#[doc = "Address of last transmit descriptor"]
pub mod outlink_dscr_bf0;
#[doc = "Status register of receiving data\n\nRead-only, reset value `0`. Fields: [`R`](in_st::R)."]
pub type IN_ST = crate::Reg<in_st::IN_ST_SPEC>;
#[doc = "Status register of receiving data"]
pub mod in_st;
#[doc = "Status register of transmitting data\n\nRead-only, reset value `0`. Fields: [`R`](out_st::R)."]
pub type OUT_ST = crate::Reg<out_st::OUT_ST_SPEC>;
#[doc = "Status register of transmitting data"]
pub mod out_st;
pub use crate::aes::{date, DATE};
