#[doc = "Register `RX_CH_ARB_WEIGHT_CH1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CH_ARB_WEIGHT_CH1` writer"]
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
    #[doc = "Bits 0:3 - Configures the weight(i.e the number of tokens) of RX channel1"]
    #[inline(always)]
    pub fn rx_arb_weight_value_ch1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the weight(i.e the number of tokens) of RX channel1"]
    #[inline(always)]
    pub fn rx_arb_weight_value_ch1(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_CH_ARB_WEIGHT_CH1_SPEC, 4> {
        <crate::FieldWriter<'_, RX_CH_ARB_WEIGHT_CH1_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`RX_CH_ARB_WEIGHT_CH1` register"]
pub struct RX_CH_ARB_WEIGHT_CH1_SPEC;
unsafe impl crate::RegisterSpec for RX_CH_ARB_WEIGHT_CH1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
