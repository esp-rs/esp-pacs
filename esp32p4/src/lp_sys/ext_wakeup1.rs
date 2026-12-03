#[doc = "Register `EXT_WAKEUP1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP1` writer"]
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
    #[doc = "Bits 0:15 - Bitmap to select RTC pads for ext wakeup1"]
    #[inline(always)]
    pub fn sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Bitmap to select RTC pads for ext wakeup1"]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EXT_WAKEUP1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - clear ext wakeup1 status"]
    #[inline(always)]
    pub fn status_clr(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP1_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP1_SPEC>>::new(self, 16)
    }
}
#[doc = "`EXT_WAKEUP1` register"]
pub struct EXT_WAKEUP1_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
