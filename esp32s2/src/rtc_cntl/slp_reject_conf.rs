#[doc = "Register `SLP_REJECT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_REJECT_CONF` writer"]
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
    #[doc = "Bits 13:29 - Set this bit to enable reject-to-sleep."]
    #[inline(always)]
    pub fn sleep_reject_ena(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 13) & 0x0001_ffff)
    }
    #[doc = "Bit 30 - Set this bit to enable reject-to-light-sleep."]
    #[inline(always)]
    pub fn light_slp_reject_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to enable reject-to-deep-sleep."]
    #[inline(always)]
    pub fn deep_slp_reject_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 13:29 - Set this bit to enable reject-to-sleep."]
    #[inline(always)]
    pub fn sleep_reject_ena(&mut self) -> crate::FieldWriter<'_, SLP_REJECT_CONF_SPEC, 17, u32> {
        <crate::FieldWriter<'_, SLP_REJECT_CONF_SPEC, 17, u32>>::new(self, 13)
    }
    #[doc = "Bit 30 - Set this bit to enable reject-to-light-sleep."]
    #[inline(always)]
    pub fn light_slp_reject_en(&mut self) -> crate::BitWriter<'_, SLP_REJECT_CONF_SPEC> {
        <crate::BitWriter<'_, SLP_REJECT_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to enable reject-to-deep-sleep."]
    #[inline(always)]
    pub fn deep_slp_reject_en(&mut self) -> crate::BitWriter<'_, SLP_REJECT_CONF_SPEC> {
        <crate::BitWriter<'_, SLP_REJECT_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLP_REJECT_CONF` register"]
pub struct SLP_REJECT_CONF_SPEC;
unsafe impl crate::RegisterSpec for SLP_REJECT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
