#[doc = "Register `CH%s_RX_CARRIER_RM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_RX_CARRIER_RM` writer"]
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
    #[doc = "Bits 0:15 - Configures the low level period in a carrier modulation mode for channel %s. \\\\ The low level period in a carrier modulation mode is (RMT_CARRIER_LOW_THRES_CH%s + 1) for channel %s. \\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn carrier_low_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Configures the high level period in a carrier modulation mode for channel %s. \\\\ The high level period in a carrier modulation mode is (REG_RMT_REG_CARRIER_HIGH_THRES_CH%s + 1) for channel %s.\\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn carrier_high_thres(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Configures the low level period in a carrier modulation mode for channel %s. \\\\ The low level period in a carrier modulation mode is (RMT_CARRIER_LOW_THRES_CH%s + 1) for channel %s. \\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn carrier_low_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CARRIER_RM_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CH_RX_CARRIER_RM_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configures the high level period in a carrier modulation mode for channel %s. \\\\ The high level period in a carrier modulation mode is (REG_RMT_REG_CARRIER_HIGH_THRES_CH%s + 1) for channel %s.\\\\ Measurement unit: clk_div\\\\"]
    #[inline(always)]
    pub fn carrier_high_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CARRIER_RM_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CH_RX_CARRIER_RM_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`CH%s_RX_CARRIER_RM` register"]
pub struct CH_RX_CARRIER_RM_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_CARRIER_RM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
