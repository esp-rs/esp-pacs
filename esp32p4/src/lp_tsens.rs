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
    #[doc = "0x00 - Tsens configuration."]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Tsens configuration."]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Tsens interrupt raw registers."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Tsens interrupt status registers."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Tsens interrupt enable registers."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Tsens interrupt clear registers."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Tsens regbank configuration registers."]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Tsens wakeup interrupt enable assert."]
    #[inline(always)]
    pub const fn int_ena_w1ts(self) -> INT_ENA_W1TS {
        unsafe { <INT_ENA_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Tsens wakeup interrupt enable deassert."]
    #[inline(always)]
    pub const fn int_ena_w1tc(self) -> INT_ENA_W1TC {
        unsafe { <INT_ENA_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Tsens wakeup control registers."]
    #[inline(always)]
    pub const fn wakeup_ctrl(self) -> WAKEUP_CTRL {
        unsafe { <WAKEUP_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Hardware automatic sampling control registers."]
    #[inline(always)]
    pub const fn sample_rate(self) -> SAMPLE_RATE {
        unsafe { <SAMPLE_RATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - N/A"]
    #[inline(always)]
    pub const fn rnd_eco_cs(self) -> RND_ECO_CS {
        unsafe { <RND_ECO_CS>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
}
#[doc = "Tsens configuration.\n\nRead-write, reset value `0x0001_9400`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "Tsens configuration."]
pub mod ctrl;
#[doc = "Tsens configuration.\n\nRead-write, reset value `0x4002`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "Tsens configuration."]
pub mod ctrl2;
#[doc = "Tsens interrupt raw registers.\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Tsens interrupt raw registers."]
pub mod int_raw;
#[doc = "Tsens interrupt status registers.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Tsens interrupt status registers."]
pub mod int_st;
#[doc = "Tsens interrupt enable registers.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Tsens interrupt enable registers."]
pub mod int_ena;
#[doc = "Tsens interrupt clear registers.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Tsens interrupt clear registers."]
pub mod int_clr;
#[doc = "Tsens regbank configuration registers.\n\nRead-write, reset value `0`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "Tsens regbank configuration registers."]
pub mod clk_conf;
#[doc = "Tsens wakeup interrupt enable assert.\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_w1ts::W)."]
pub type INT_ENA_W1TS = crate::Reg<int_ena_w1ts::INT_ENA_W1TS_SPEC>;
#[doc = "Tsens wakeup interrupt enable assert."]
pub mod int_ena_w1ts;
#[doc = "Tsens wakeup interrupt enable deassert.\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_w1tc::W)."]
pub type INT_ENA_W1TC = crate::Reg<int_ena_w1tc::INT_ENA_W1TC_SPEC>;
#[doc = "Tsens wakeup interrupt enable deassert."]
pub mod int_ena_w1tc;
#[doc = "Tsens wakeup control registers.\n\nRead-write, reset value `0x003f_c000`. Fields: [`R`](wakeup_ctrl::R), [`W`](wakeup_ctrl::W)."]
pub type WAKEUP_CTRL = crate::Reg<wakeup_ctrl::WAKEUP_CTRL_SPEC>;
#[doc = "Tsens wakeup control registers."]
pub mod wakeup_ctrl;
#[doc = "Hardware automatic sampling control registers.\n\nRead-write, reset value `0x14`. Fields: [`R`](sample_rate::R), [`W`](sample_rate::W)."]
pub type SAMPLE_RATE = crate::Reg<sample_rate::SAMPLE_RATE_SPEC>;
#[doc = "Hardware automatic sampling control registers."]
pub mod sample_rate;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_low;
#[doc = "N/A\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_high;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_cs::R), [`W`](rnd_eco_cs::W)."]
pub type RND_ECO_CS = crate::Reg<rnd_eco_cs::RND_ECO_CS_SPEC>;
#[doc = "N/A"]
pub mod rnd_eco_cs;
