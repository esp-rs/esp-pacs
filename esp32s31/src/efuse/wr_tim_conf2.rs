#[doc = "Register `WR_TIM_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WR_TIM_CONF2` writer"]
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
    #[doc = "Bits 0:15 - Configures the power outage time for VDDQ. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn pwr_off_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Configures the active programming time (>10us). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tpgm(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Configures the power outage time for VDDQ. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn pwr_off_num(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, WR_TIM_CONF2_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configures the active programming time (>10us). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tpgm(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, WR_TIM_CONF2_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`WR_TIM_CONF2` register"]
pub struct WR_TIM_CONF2_SPEC;
unsafe impl crate::RegisterSpec for WR_TIM_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00f0_01e0;
}
