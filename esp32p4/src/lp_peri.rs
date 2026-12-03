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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn core_clk_sel(self) -> CORE_CLK_SEL {
        unsafe { <CORE_CLK_SEL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn reset_en(self) -> RESET_EN {
        unsafe { <RESET_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn cpu(self) -> CPU {
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn mem_ctrl(self) -> MEM_CTRL {
        unsafe { <MEM_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn adc_ctrl(self) -> ADC_CTRL {
        unsafe { <ADC_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn lp_i2s_rxclk_div_num(self) -> LP_I2S_RXCLK_DIV_NUM {
        unsafe { <LP_I2S_RXCLK_DIV_NUM>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn lp_i2s_rxclk_div_xyz(self) -> LP_I2S_RXCLK_DIV_XYZ {
        unsafe { <LP_I2S_RXCLK_DIV_XYZ>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn lp_i2s_txclk_div_num(self) -> LP_I2S_TXCLK_DIV_NUM {
        unsafe { <LP_I2S_TXCLK_DIV_NUM>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn lp_i2s_txclk_div_xyz(self) -> LP_I2S_TXCLK_DIV_XYZ {
        unsafe { <LP_I2S_TXCLK_DIV_XYZ>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x7fff_0000`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "need_des"]
pub mod clk_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](core_clk_sel::R), [`W`](core_clk_sel::W)."]
pub type CORE_CLK_SEL = crate::Reg<core_clk_sel::CORE_CLK_SEL_SPEC>;
#[doc = "need_des"]
pub mod core_clk_sel;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](reset_en::R), [`W`](reset_en::W)."]
pub type RESET_EN = crate::Reg<reset_en::RESET_EN_SPEC>;
#[doc = "need_des"]
pub mod reset_en;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](cpu::R), [`W`](cpu::W)."]
pub type CPU = crate::Reg<cpu::CPU_SPEC>;
#[doc = "need_des"]
pub mod cpu;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](mem_ctrl::R), [`W`](mem_ctrl::W)."]
pub type MEM_CTRL = crate::Reg<mem_ctrl::MEM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod mem_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0404_0400`. Fields: [`R`](adc_ctrl::R), [`W`](adc_ctrl::W)."]
pub type ADC_CTRL = crate::Reg<adc_ctrl::ADC_CTRL_SPEC>;
#[doc = "need_des"]
pub mod adc_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0200_0000`. Fields: [`R`](lp_i2s_rxclk_div_num::R), [`W`](lp_i2s_rxclk_div_num::W)."]
pub type LP_I2S_RXCLK_DIV_NUM = crate::Reg<lp_i2s_rxclk_div_num::LP_I2S_RXCLK_DIV_NUM_SPEC>;
#[doc = "need_des"]
pub mod lp_i2s_rxclk_div_num;
#[doc = "need_des\n\nRead-write, reset value `0x4000`. Fields: [`R`](lp_i2s_rxclk_div_xyz::R), [`W`](lp_i2s_rxclk_div_xyz::W)."]
pub type LP_I2S_RXCLK_DIV_XYZ = crate::Reg<lp_i2s_rxclk_div_xyz::LP_I2S_RXCLK_DIV_XYZ_SPEC>;
#[doc = "need_des"]
pub mod lp_i2s_rxclk_div_xyz;
#[doc = "need_des\n\nRead-write, reset value `0x0200_0000`. Fields: [`R`](lp_i2s_txclk_div_num::R), [`W`](lp_i2s_txclk_div_num::W)."]
pub type LP_I2S_TXCLK_DIV_NUM = crate::Reg<lp_i2s_txclk_div_num::LP_I2S_TXCLK_DIV_NUM_SPEC>;
#[doc = "need_des"]
pub mod lp_i2s_txclk_div_num;
#[doc = "need_des\n\nRead-write, reset value `0x4000`. Fields: [`R`](lp_i2s_txclk_div_xyz::R), [`W`](lp_i2s_txclk_div_xyz::W)."]
pub type LP_I2S_TXCLK_DIV_XYZ = crate::Reg<lp_i2s_txclk_div_xyz::LP_I2S_TXCLK_DIV_XYZ_SPEC>;
#[doc = "need_des"]
pub mod lp_i2s_txclk_div_xyz;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
