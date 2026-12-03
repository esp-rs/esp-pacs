#[doc = "Register `CH%s_TX_LIM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_TX_LIM` writer"]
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
    #[doc = "Bits 0:8 - Configures the maximum entries that channel %s can send out."]
    #[inline(always)]
    pub fn tx_lim(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:18 - Configures the maximum loop count when Continuous TX mode is valid."]
    #[inline(always)]
    pub fn tx_loop_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x03ff) as u16)
    }
    #[doc = "Bit 19 - Configures whether to enable loop count. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn tx_loop_cnt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether to enable the loop send stop function after the loop counter counts to loop number for channel %s. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn loop_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - Configures the maximum entries that channel %s can send out."]
    #[inline(always)]
    pub fn tx_lim(&mut self) -> crate::FieldWriter<'_, CH_TX_LIM_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CH_TX_LIM_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:18 - Configures the maximum loop count when Continuous TX mode is valid."]
    #[inline(always)]
    pub fn tx_loop_num(&mut self) -> crate::FieldWriter<'_, CH_TX_LIM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_TX_LIM_SPEC, 10, u16>>::new(self, 9)
    }
    #[doc = "Bit 19 - Configures whether to enable loop count. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn tx_loop_cnt_en(&mut self) -> crate::BitWriter<'_, CH_TX_LIM_SPEC> {
        <crate::BitWriter<'_, CH_TX_LIM_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether to reset the loop count when tx_conti_mode is valid. \\\\ 0: No effect\\\\ 1: Reset\\\\"]
    #[inline(always)]
    pub fn loop_count_reset(&mut self) -> crate::BitWriter<'_, CH_TX_LIM_SPEC> {
        <crate::BitWriter<'_, CH_TX_LIM_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether to enable the loop send stop function after the loop counter counts to loop number for channel %s. \\\\ 0: No effect\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn loop_stop_en(&mut self) -> crate::BitWriter<'_, CH_TX_LIM_SPEC> {
        <crate::BitWriter<'_, CH_TX_LIM_SPEC>>::new(self, 21)
    }
}
#[doc = "`CH%s_TX_LIM` register"]
pub struct CH_TX_LIM_SPEC;
unsafe impl crate::RegisterSpec for CH_TX_LIM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
