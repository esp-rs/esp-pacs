#[doc = "Register `CH%sCARRIER_DUTY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%sCARRIER_DUTY` writer"]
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
    #[doc = "Bits 0:15 - Configures carrier wave's low level clock period for channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn carrier_low(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Configures carrier wave's high level clock period for channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn carrier_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures carrier wave's low level clock period for channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn carrier_low(&mut self) -> crate::FieldWriter<'_, CHCARRIER_DUTY_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CHCARRIER_DUTY_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configures carrier wave's high level clock period for channel %s. \\\\ Measurement unit: rmt_sclk\\\\"]
    #[inline(always)]
    pub fn carrier_high(&mut self) -> crate::FieldWriter<'_, CHCARRIER_DUTY_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CHCARRIER_DUTY_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`CH%sCARRIER_DUTY` register"]
pub struct CHCARRIER_DUTY_SPEC;
unsafe impl crate::RegisterSpec for CHCARRIER_DUTY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0040;
}
