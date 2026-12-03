#[doc = "Register `THRES_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `THRES_CTRL` writer"]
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
    #[doc = "Bit 27 - Need add description"]
    #[inline(always)]
    pub fn thres_all_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Need add description"]
    #[inline(always)]
    pub fn thres3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Need add description"]
    #[inline(always)]
    pub fn thres2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Need add description"]
    #[inline(always)]
    pub fn thres1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Need add description"]
    #[inline(always)]
    pub fn thres0_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 27 - Need add description"]
    #[inline(always)]
    pub fn thres_all_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Need add description"]
    #[inline(always)]
    pub fn thres3_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Need add description"]
    #[inline(always)]
    pub fn thres2_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Need add description"]
    #[inline(always)]
    pub fn thres1_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Need add description"]
    #[inline(always)]
    pub fn thres0_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`THRES_CTRL` register"]
pub struct THRES_CTRL_SPEC;
unsafe impl crate::RegisterSpec for THRES_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
