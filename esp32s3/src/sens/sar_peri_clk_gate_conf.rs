#[doc = "Register `SAR_PERI_CLK_GATE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_PERI_CLK_GATE_CONF` writer"]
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
    #[doc = "Bit 27 - enable rtc i2c clock"]
    #[inline(always)]
    pub fn rtc_i2c_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 29 - enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enbale saradc clock"]
    #[inline(always)]
    pub fn saradc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable io_mux clock"]
    #[inline(always)]
    pub fn iomux_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 27 - enable rtc i2c clock"]
    #[inline(always)]
    pub fn rtc_i2c_clk_en(&mut self) -> crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 29 - enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&mut self) -> crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - enbale saradc clock"]
    #[inline(always)]
    pub fn saradc_clk_en(&mut self) -> crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable io_mux clock"]
    #[inline(always)]
    pub fn iomux_clk_en(&mut self) -> crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_CLK_GATE_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SAR_PERI_CLK_GATE_CONF` register"]
pub struct SAR_PERI_CLK_GATE_CONF_SPEC;
unsafe impl crate::RegisterSpec for SAR_PERI_CLK_GATE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
