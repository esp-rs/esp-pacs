#[doc = "Register `MSPI_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MSPI_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Set as one within (0,1,2) to generate div1(default)/div2/div4 of low-speed clock-source to drive clk_mspi_fast. Only avaiable whe the clck-source is a low-speed clock-source such as XTAL/FOSC."]
    #[inline(always)]
    pub fn mspi_fast_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - Configures the clock source for MSPI.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn mspi_func_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Set 1 to enable mspi func clock"]
    #[inline(always)]
    pub fn mspi_func_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set 0 to reset axi_clock domain of mspi module"]
    #[inline(always)]
    pub fn mspi_axi_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Set as one within (0,1,2) to generate div1(default)/div2/div4 of low-speed clock-source to drive clk_mspi_fast. Only avaiable whe the clck-source is a low-speed clock-source such as XTAL/FOSC."]
    #[inline(always)]
    pub fn mspi_fast_div_num(&mut self) -> crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:9 - Configures the clock source for MSPI.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn mspi_func_clk_sel(&mut self) -> crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MSPI_CLK_CONF_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bit 10 - Set 1 to enable mspi func clock"]
    #[inline(always)]
    pub fn mspi_func_clk_en(&mut self) -> crate::BitWriter<'_, MSPI_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CLK_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set 0 to reset axi_clock domain of mspi module"]
    #[inline(always)]
    pub fn mspi_axi_rst_en(&mut self) -> crate::BitWriter<'_, MSPI_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CLK_CONF_SPEC>>::new(self, 11)
    }
}
#[doc = "`MSPI_CLK_CONF` register"]
pub struct MSPI_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for MSPI_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400;
}
