#[doc = "Register `SLP_WAKEUP_CNTL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL1` writer"]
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
    #[doc = "Bits 0:30 - need_des"]
    #[inline(always)]
    pub fn sleep_reject_ena(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn slp_reject_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:30 - need_des"]
    #[inline(always)]
    pub fn sleep_reject_ena(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL1_SPEC, 31, u32> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL1_SPEC, 31, u32>>::new(self, 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn slp_reject_en(&mut self) -> crate::BitWriter<'_, SLP_WAKEUP_CNTL1_SPEC> {
        <crate::BitWriter<'_, SLP_WAKEUP_CNTL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLP_WAKEUP_CNTL1` register"]
pub struct SLP_WAKEUP_CNTL1_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
