#[doc = "Register `SARADC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SARADC_CONF` writer"]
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
    #[doc = "Bit 0 - no use"]
    #[inline(always)]
    pub fn saradc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to reset function_register of saradc module"]
    #[inline(always)]
    pub fn saradc_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable saradc apb clock"]
    #[inline(always)]
    pub fn saradc_reg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to reset apb_register of saradc module"]
    #[inline(always)]
    pub fn saradc_reg_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - no use"]
    #[inline(always)]
    pub fn saradc_clk_en(&mut self) -> crate::BitWriter<'_, SARADC_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to reset function_register of saradc module"]
    #[inline(always)]
    pub fn saradc_rst_en(&mut self) -> crate::BitWriter<'_, SARADC_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable saradc apb clock"]
    #[inline(always)]
    pub fn saradc_reg_clk_en(&mut self) -> crate::BitWriter<'_, SARADC_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to reset apb_register of saradc module"]
    #[inline(always)]
    pub fn saradc_reg_rst_en(&mut self) -> crate::BitWriter<'_, SARADC_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CONF_SPEC>>::new(self, 3)
    }
}
#[doc = "`SARADC_CONF` register"]
pub struct SARADC_CONF_SPEC;
unsafe impl crate::RegisterSpec for SARADC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
