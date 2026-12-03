#[doc = "Register `TSF_CFG%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSF_CFG%s` writer"]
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
    #[doc = "Bit 26 - Set by tsf_hal_set_tbtt_enable"]
    #[inline(always)]
    pub fn tbtt_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Bits 27 and 28 are set together with TSF_ENABLE by tsf_hal_set_tsf_enable, meaning unknown"]
    #[inline(always)]
    pub fn tsf_enable_aux(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 31 - Enables the TSF counter, checked by tsf_hal_is_tsf_enabled"]
    #[inline(always)]
    pub fn tsf_enable(&self) -> crate::BitReader {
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
    #[doc = "Bit 26 - Set by tsf_hal_set_tbtt_enable"]
    #[inline(always)]
    pub fn tbtt_enable(&mut self) -> crate::BitWriter<'_, TSF_CFG_SPEC> {
        <crate::BitWriter<'_, TSF_CFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:28 - Bits 27 and 28 are set together with TSF_ENABLE by tsf_hal_set_tsf_enable, meaning unknown"]
    #[inline(always)]
    pub fn tsf_enable_aux(&mut self) -> crate::FieldWriter<'_, TSF_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, TSF_CFG_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bit 31 - Enables the TSF counter, checked by tsf_hal_is_tsf_enabled"]
    #[inline(always)]
    pub fn tsf_enable(&mut self) -> crate::BitWriter<'_, TSF_CFG_SPEC> {
        <crate::BitWriter<'_, TSF_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`TSF_CFG%s` register"]
pub struct TSF_CFG_SPEC;
unsafe impl crate::RegisterSpec for TSF_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
