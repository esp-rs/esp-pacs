#[doc = "Register `LEDC_SCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LEDC_SCLK_CONF` writer"]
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
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): do not select anyone clock, 1: 80MHz, 2: FOSC, 3: XTAL."]
    #[inline(always)]
    pub fn ledc_sclk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable ledc function clock"]
    #[inline(always)]
    pub fn ledc_sclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): do not select anyone clock, 1: 80MHz, 2: FOSC, 3: XTAL."]
    #[inline(always)]
    pub fn ledc_sclk_sel(&mut self) -> crate::FieldWriter<'_, LEDC_SCLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, LEDC_SCLK_CONF_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable ledc function clock"]
    #[inline(always)]
    pub fn ledc_sclk_en(&mut self) -> crate::BitWriter<'_, LEDC_SCLK_CONF_SPEC> {
        <crate::BitWriter<'_, LEDC_SCLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`LEDC_SCLK_CONF` register"]
pub struct LEDC_SCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for LEDC_SCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
