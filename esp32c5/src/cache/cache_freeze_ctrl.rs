#[doc = "Register `CACHE_FREEZE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_FREEZE_CTRL` writer"]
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
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn icache2_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn icache2_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 16 - The bit is used to enable freeze operation on Cache. It can be cleared by software."]
    #[inline(always)]
    pub fn cache_freeze_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - The bit is used to configure mode of freeze operation Cache. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn cache_freeze_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - The bit is used to indicate whether freeze operation on Cache is finished or not. 0: not finished. 1: finished."]
    #[inline(always)]
    pub fn cache_freeze_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn icache2_freeze_en(&mut self) -> crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn icache2_freeze_mode(&mut self) -> crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 16 - The bit is used to enable freeze operation on Cache. It can be cleared by software."]
    #[inline(always)]
    pub fn cache_freeze_en(&mut self) -> crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - The bit is used to configure mode of freeze operation Cache. 0: a miss-access will not stuck. 1: a miss-access will stuck."]
    #[inline(always)]
    pub fn cache_freeze_mode(&mut self) -> crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FREEZE_CTRL_SPEC>>::new(self, 17)
    }
}
#[doc = "`CACHE_FREEZE_CTRL` register"]
pub struct CACHE_FREEZE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_FREEZE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
