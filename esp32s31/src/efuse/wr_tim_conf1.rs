#[doc = "Register `WR_TIM_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WR_TIM_CONF1` writer"]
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
    #[doc = "Bits 0:7 - Configures the programming setup time (>14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tsup_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:23 - Configures the power up time for VDDQ (>reg_dac_clk_div*reg_dac_clk_div). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn pwr_on_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:31 - Configures the programming hold time (>=11ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn thp_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the programming setup time (>14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tsup_a(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:23 - Configures the power up time for VDDQ (>reg_dac_clk_div*reg_dac_clk_div). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn pwr_on_num(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 16, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:31 - Configures the programming hold time (>=11ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn thp_a(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, WR_TIM_CONF1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`WR_TIM_CONF1` register"]
pub struct WR_TIM_CONF1_SPEC;
unsafe impl crate::RegisterSpec for WR_TIM_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0139_9a01;
}
