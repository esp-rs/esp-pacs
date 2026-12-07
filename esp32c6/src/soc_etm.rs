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
    #[doc = "0x00 - channel enable register"]
    #[inline(always)]
    pub const fn ch_ena_ad0(self) -> CH_ENA_AD0 {
        unsafe { <CH_ENA_AD0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - channel enable set register"]
    #[inline(always)]
    pub const fn ch_ena_ad0_set(self) -> CH_ENA_AD0_SET {
        unsafe { <CH_ENA_AD0_SET>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - channel enable clear register"]
    #[inline(always)]
    pub const fn ch_ena_ad0_clr(self) -> CH_ENA_AD0_CLR {
        unsafe { <CH_ENA_AD0_CLR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - channel enable register"]
    #[inline(always)]
    pub const fn ch_ena_ad1(self) -> CH_ENA_AD1 {
        unsafe { <CH_ENA_AD1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - channel enable set register"]
    #[inline(always)]
    pub const fn ch_ena_ad1_set(self) -> CH_ENA_AD1_SET {
        unsafe { <CH_ENA_AD1_SET>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - channel enable clear register"]
    #[inline(always)]
    pub const fn ch_ena_ad1_clr(self) -> CH_ENA_AD1_CLR {
        unsafe { <CH_ENA_AD1_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18..0x1a8 - Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 50][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(24 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18..0x1a8 - Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(24), 8, 50) }
    }
    #[doc = "0x1a8 - etm clock enable register"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - etm date register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
}
#[doc = "channel enable register\n\nRead-write, reset value `0`. Fields: [`R`](ch_ena_ad0::R), [`W`](ch_ena_ad0::W)."]
pub type CH_ENA_AD0 = crate::Reg<ch_ena_ad0::CH_ENA_AD0_SPEC>;
#[doc = "channel enable register"]
pub mod ch_ena_ad0;
#[doc = "channel enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad0_set::W)."]
pub type CH_ENA_AD0_SET = crate::Reg<ch_ena_ad0_set::CH_ENA_AD0_SET_SPEC>;
#[doc = "channel enable set register"]
pub mod ch_ena_ad0_set;
#[doc = "channel enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad0_clr::W)."]
pub type CH_ENA_AD0_CLR = crate::Reg<ch_ena_ad0_clr::CH_ENA_AD0_CLR_SPEC>;
#[doc = "channel enable clear register"]
pub mod ch_ena_ad0_clr;
#[doc = "channel enable register\n\nRead-write, reset value `0`. Fields: [`R`](ch_ena_ad1::R), [`W`](ch_ena_ad1::W)."]
pub type CH_ENA_AD1 = crate::Reg<ch_ena_ad1::CH_ENA_AD1_SPEC>;
#[doc = "channel enable register"]
pub mod ch_ena_ad1;
#[doc = "channel enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad1_set::W)."]
pub type CH_ENA_AD1_SET = crate::Reg<ch_ena_ad1_set::CH_ENA_AD1_SET_SPEC>;
#[doc = "channel enable set register"]
pub mod ch_ena_ad1_set;
#[doc = "channel enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad1_clr::W)."]
pub type CH_ENA_AD1_CLR = crate::Reg<ch_ena_ad1_clr::CH_ENA_AD1_CLR_SPEC>;
#[doc = "channel enable clear register"]
pub mod ch_ena_ad1_clr;
#[doc = "Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
pub mod ch;
#[doc = "etm clock enable register\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "etm clock enable register"]
pub mod clk_en;
pub use crate::aes::{date, DATE};
