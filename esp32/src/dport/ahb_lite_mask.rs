#[doc = "Register `AHB_LITE_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_LITE_MASK` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pro(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn app(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn sdio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn prodport(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn appdport(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn ahb_lite_sdhost_pid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pro(&mut self) -> crate::BitWriter<'_, AHB_LITE_MASK_SPEC> {
        <crate::BitWriter<'_, AHB_LITE_MASK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn app(&mut self) -> crate::BitWriter<'_, AHB_LITE_MASK_SPEC> {
        <crate::BitWriter<'_, AHB_LITE_MASK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn sdio(&mut self) -> crate::BitWriter<'_, AHB_LITE_MASK_SPEC> {
        <crate::BitWriter<'_, AHB_LITE_MASK_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn prodport(&mut self) -> crate::BitWriter<'_, AHB_LITE_MASK_SPEC> {
        <crate::BitWriter<'_, AHB_LITE_MASK_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn appdport(&mut self) -> crate::BitWriter<'_, AHB_LITE_MASK_SPEC> {
        <crate::BitWriter<'_, AHB_LITE_MASK_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn ahb_lite_sdhost_pid(&mut self) -> crate::FieldWriter<'_, AHB_LITE_MASK_SPEC, 3> {
        <crate::FieldWriter<'_, AHB_LITE_MASK_SPEC, 3>>::new(self, 11)
    }
}
#[doc = "`AHB_LITE_MASK` register"]
pub struct AHB_LITE_MASK_SPEC;
unsafe impl crate::RegisterSpec for AHB_LITE_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
