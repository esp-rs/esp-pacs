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
    #[doc = "0x00 - USB_DEVICE_EP1_REG."]
    #[inline(always)]
    pub const fn ep1(self) -> EP1 {
        unsafe { <EP1>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - USB_DEVICE_EP1_CONF_REG."]
    #[inline(always)]
    pub const fn ep1_conf(self) -> EP1_CONF {
        unsafe { <EP1_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - USB_DEVICE_INT_RAW_REG."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - USB_DEVICE_INT_ST_REG."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - USB_DEVICE_INT_ENA_REG."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - USB_DEVICE_INT_CLR_REG."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - USB_DEVICE_CONF0_REG."]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - USB_DEVICE_TEST_REG."]
    #[inline(always)]
    pub const fn test(self) -> TEST {
        unsafe { <TEST>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - USB_DEVICE_JFIFO_ST_REG."]
    #[inline(always)]
    pub const fn jfifo_st(self) -> JFIFO_ST {
        unsafe { <JFIFO_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - USB_DEVICE_FRAM_NUM_REG."]
    #[inline(always)]
    pub const fn fram_num(self) -> FRAM_NUM {
        unsafe { <FRAM_NUM>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - USB_DEVICE_IN_EP0_ST_REG."]
    #[inline(always)]
    pub const fn in_ep0_st(self) -> IN_EP0_ST {
        unsafe { <IN_EP0_ST>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - USB_DEVICE_IN_EP1_ST_REG."]
    #[inline(always)]
    pub const fn in_ep1_st(self) -> IN_EP1_ST {
        unsafe { <IN_EP1_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - USB_DEVICE_IN_EP2_ST_REG."]
    #[inline(always)]
    pub const fn in_ep2_st(self) -> IN_EP2_ST {
        unsafe { <IN_EP2_ST>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - USB_DEVICE_IN_EP3_ST_REG."]
    #[inline(always)]
    pub const fn in_ep3_st(self) -> IN_EP3_ST {
        unsafe { <IN_EP3_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - USB_DEVICE_OUT_EP0_ST_REG."]
    #[inline(always)]
    pub const fn out_ep0_st(self) -> OUT_EP0_ST {
        unsafe { <OUT_EP0_ST>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - USB_DEVICE_OUT_EP1_ST_REG."]
    #[inline(always)]
    pub const fn out_ep1_st(self) -> OUT_EP1_ST {
        unsafe { <OUT_EP1_ST>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - USB_DEVICE_OUT_EP2_ST_REG."]
    #[inline(always)]
    pub const fn out_ep2_st(self) -> OUT_EP2_ST {
        unsafe { <OUT_EP2_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - USB_DEVICE_MISC_CONF_REG."]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - USB_DEVICE_MEM_CONF_REG."]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x80 - USB_DEVICE_DATE_REG."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "USB_DEVICE_EP1_REG.\n\nRead-write, reset value `0`. Fields: [`R`](ep1::R), [`W`](ep1::W)."]
pub type EP1 = crate::Reg<ep1::EP1_SPEC>;
#[doc = "USB_DEVICE_EP1_REG."]
pub mod ep1;
#[doc = "USB_DEVICE_EP1_CONF_REG.\n\nRead-write, reset value `0x02`. Fields: [`R`](ep1_conf::R), [`W`](ep1_conf::W)."]
pub type EP1_CONF = crate::Reg<ep1_conf::EP1_CONF_SPEC>;
#[doc = "USB_DEVICE_EP1_CONF_REG."]
pub mod ep1_conf;
#[doc = "USB_DEVICE_INT_RAW_REG.\n\nRead-write, reset value `0x08`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "USB_DEVICE_INT_RAW_REG."]
pub mod int_raw;
#[doc = "USB_DEVICE_INT_ST_REG.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "USB_DEVICE_INT_ST_REG."]
pub mod int_st;
#[doc = "USB_DEVICE_INT_ENA_REG.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "USB_DEVICE_INT_ENA_REG."]
pub mod int_ena;
#[doc = "USB_DEVICE_INT_CLR_REG.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "USB_DEVICE_INT_CLR_REG."]
pub mod int_clr;
#[doc = "USB_DEVICE_CONF0_REG.\n\nRead-write, reset value `0x4200`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "USB_DEVICE_CONF0_REG."]
pub mod conf0;
#[doc = "USB_DEVICE_TEST_REG.\n\nRead-write, reset value `0`. Fields: [`R`](test::R), [`W`](test::W)."]
pub type TEST = crate::Reg<test::TEST_SPEC>;
#[doc = "USB_DEVICE_TEST_REG."]
pub mod test;
#[doc = "USB_DEVICE_JFIFO_ST_REG.\n\nRead-write, reset value `0x44`. Fields: [`R`](jfifo_st::R), [`W`](jfifo_st::W)."]
pub type JFIFO_ST = crate::Reg<jfifo_st::JFIFO_ST_SPEC>;
#[doc = "USB_DEVICE_JFIFO_ST_REG."]
pub mod jfifo_st;
#[doc = "USB_DEVICE_FRAM_NUM_REG.\n\nRead-only, reset value `0`. Fields: [`R`](fram_num::R)."]
pub type FRAM_NUM = crate::Reg<fram_num::FRAM_NUM_SPEC>;
#[doc = "USB_DEVICE_FRAM_NUM_REG."]
pub mod fram_num;
#[doc = "USB_DEVICE_IN_EP0_ST_REG.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep0_st::R)."]
pub type IN_EP0_ST = crate::Reg<in_ep0_st::IN_EP0_ST_SPEC>;
#[doc = "USB_DEVICE_IN_EP0_ST_REG."]
pub mod in_ep0_st;
#[doc = "USB_DEVICE_IN_EP1_ST_REG.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep1_st::R)."]
pub type IN_EP1_ST = crate::Reg<in_ep1_st::IN_EP1_ST_SPEC>;
#[doc = "USB_DEVICE_IN_EP1_ST_REG."]
pub mod in_ep1_st;
#[doc = "USB_DEVICE_IN_EP2_ST_REG.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep2_st::R)."]
pub type IN_EP2_ST = crate::Reg<in_ep2_st::IN_EP2_ST_SPEC>;
#[doc = "USB_DEVICE_IN_EP2_ST_REG."]
pub mod in_ep2_st;
#[doc = "USB_DEVICE_IN_EP3_ST_REG.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep3_st::R)."]
pub type IN_EP3_ST = crate::Reg<in_ep3_st::IN_EP3_ST_SPEC>;
#[doc = "USB_DEVICE_IN_EP3_ST_REG."]
pub mod in_ep3_st;
#[doc = "USB_DEVICE_OUT_EP0_ST_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep0_st::R)."]
pub type OUT_EP0_ST = crate::Reg<out_ep0_st::OUT_EP0_ST_SPEC>;
#[doc = "USB_DEVICE_OUT_EP0_ST_REG."]
pub mod out_ep0_st;
#[doc = "USB_DEVICE_OUT_EP1_ST_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep1_st::R)."]
pub type OUT_EP1_ST = crate::Reg<out_ep1_st::OUT_EP1_ST_SPEC>;
#[doc = "USB_DEVICE_OUT_EP1_ST_REG."]
pub mod out_ep1_st;
#[doc = "USB_DEVICE_OUT_EP2_ST_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep2_st::R)."]
pub type OUT_EP2_ST = crate::Reg<out_ep2_st::OUT_EP2_ST_SPEC>;
#[doc = "USB_DEVICE_OUT_EP2_ST_REG."]
pub mod out_ep2_st;
#[doc = "USB_DEVICE_MISC_CONF_REG.\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "USB_DEVICE_MISC_CONF_REG."]
pub mod misc_conf;
#[doc = "USB_DEVICE_MEM_CONF_REG.\n\nRead-write, reset value `0x02`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "USB_DEVICE_MEM_CONF_REG."]
pub mod mem_conf;
pub use crate::aes::{date, DATE};
