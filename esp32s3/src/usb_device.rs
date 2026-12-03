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
    #[doc = "0x00 - Endpoint 1 FIFO register"]
    #[inline(always)]
    pub const fn ep1(self) -> EP1 {
        unsafe { <EP1>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Endpoint 1 configure and status register"]
    #[inline(always)]
    pub const fn ep1_conf(self) -> EP1_CONF {
        unsafe { <EP1_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Raw status interrupt"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Masked interrupt"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configure 0 register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - USB Internal PHY test register"]
    #[inline(always)]
    pub const fn test(self) -> TEST {
        unsafe { <TEST>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - USB-JTAG FIFO status"]
    #[inline(always)]
    pub const fn jfifo_st(self) -> JFIFO_ST {
        unsafe { <JFIFO_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SOF frame number"]
    #[inline(always)]
    pub const fn fram_num(self) -> FRAM_NUM {
        unsafe { <FRAM_NUM>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - IN Endpoint 0 status"]
    #[inline(always)]
    pub const fn in_ep0_st(self) -> IN_EP0_ST {
        unsafe { <IN_EP0_ST>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - IN Endpoint 1 status"]
    #[inline(always)]
    pub const fn in_ep1_st(self) -> IN_EP1_ST {
        unsafe { <IN_EP1_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - IN Endpoint 2 status"]
    #[inline(always)]
    pub const fn in_ep2_st(self) -> IN_EP2_ST {
        unsafe { <IN_EP2_ST>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - IN Endpoint 3 status"]
    #[inline(always)]
    pub const fn in_ep3_st(self) -> IN_EP3_ST {
        unsafe { <IN_EP3_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - OUT Endpoint 0 status"]
    #[inline(always)]
    pub const fn out_ep0_st(self) -> OUT_EP0_ST {
        unsafe { <OUT_EP0_ST>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - OUT Endpoint 1 status"]
    #[inline(always)]
    pub const fn out_ep1_st(self) -> OUT_EP1_ST {
        unsafe { <OUT_EP1_ST>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - OUT Endpoint 2 status"]
    #[inline(always)]
    pub const fn out_ep2_st(self) -> OUT_EP2_ST {
        unsafe { <OUT_EP2_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - MISC register"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Power control"]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x80 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "Endpoint 1 FIFO register\n\nRead-write, reset value `0`. Fields: [`R`](ep1::R), [`W`](ep1::W)."]
pub type EP1 = crate::Reg<ep1::EP1_SPEC>;
#[doc = "Endpoint 1 FIFO register"]
pub mod ep1;
#[doc = "Endpoint 1 configure and status register\n\nRead-write, reset value `0x02`. Fields: [`R`](ep1_conf::R), [`W`](ep1_conf::W)."]
pub type EP1_CONF = crate::Reg<ep1_conf::EP1_CONF_SPEC>;
#[doc = "Endpoint 1 configure and status register"]
pub mod ep1_conf;
#[doc = "Raw status interrupt\n\nRead-write, reset value `0x08`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw status interrupt"]
pub mod int_raw;
#[doc = "Masked interrupt\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Configure 0 register\n\nRead-write, reset value `0x4200`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "Configure 0 register"]
pub mod conf0;
#[doc = "USB Internal PHY test register\n\nRead-write, reset value `0`. Fields: [`R`](test::R), [`W`](test::W)."]
pub type TEST = crate::Reg<test::TEST_SPEC>;
#[doc = "USB Internal PHY test register"]
pub mod test;
#[doc = "USB-JTAG FIFO status\n\nRead-write, reset value `0x44`. Fields: [`R`](jfifo_st::R), [`W`](jfifo_st::W)."]
pub type JFIFO_ST = crate::Reg<jfifo_st::JFIFO_ST_SPEC>;
#[doc = "USB-JTAG FIFO status"]
pub mod jfifo_st;
#[doc = "SOF frame number\n\nRead-only, reset value `0`. Fields: [`R`](fram_num::R)."]
pub type FRAM_NUM = crate::Reg<fram_num::FRAM_NUM_SPEC>;
#[doc = "SOF frame number"]
pub mod fram_num;
#[doc = "IN Endpoint 0 status\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep0_st::R)."]
pub type IN_EP0_ST = crate::Reg<in_ep0_st::IN_EP0_ST_SPEC>;
#[doc = "IN Endpoint 0 status"]
pub mod in_ep0_st;
#[doc = "IN Endpoint 1 status\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep1_st::R)."]
pub type IN_EP1_ST = crate::Reg<in_ep1_st::IN_EP1_ST_SPEC>;
#[doc = "IN Endpoint 1 status"]
pub mod in_ep1_st;
#[doc = "IN Endpoint 2 status\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep2_st::R)."]
pub type IN_EP2_ST = crate::Reg<in_ep2_st::IN_EP2_ST_SPEC>;
#[doc = "IN Endpoint 2 status"]
pub mod in_ep2_st;
#[doc = "IN Endpoint 3 status\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep3_st::R)."]
pub type IN_EP3_ST = crate::Reg<in_ep3_st::IN_EP3_ST_SPEC>;
#[doc = "IN Endpoint 3 status"]
pub mod in_ep3_st;
#[doc = "OUT Endpoint 0 status\n\nRead-only, reset value `0`. Fields: [`R`](out_ep0_st::R)."]
pub type OUT_EP0_ST = crate::Reg<out_ep0_st::OUT_EP0_ST_SPEC>;
#[doc = "OUT Endpoint 0 status"]
pub mod out_ep0_st;
#[doc = "OUT Endpoint 1 status\n\nRead-only, reset value `0`. Fields: [`R`](out_ep1_st::R)."]
pub type OUT_EP1_ST = crate::Reg<out_ep1_st::OUT_EP1_ST_SPEC>;
#[doc = "OUT Endpoint 1 status"]
pub mod out_ep1_st;
#[doc = "OUT Endpoint 2 status\n\nRead-only, reset value `0`. Fields: [`R`](out_ep2_st::R)."]
pub type OUT_EP2_ST = crate::Reg<out_ep2_st::OUT_EP2_ST_SPEC>;
#[doc = "OUT Endpoint 2 status"]
pub mod out_ep2_st;
#[doc = "MISC register\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "MISC register"]
pub mod misc_conf;
#[doc = "Power control\n\nRead-write, reset value `0x02`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "Power control"]
pub mod mem_conf;
pub use crate::aes::{date, DATE};
