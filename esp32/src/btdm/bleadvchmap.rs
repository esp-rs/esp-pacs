#[doc = "Register `BLEADVCHMAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEADVCHMAP` writer"]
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
    #[doc = "Bit 0 - Use channel 37 to send advertisements"]
    #[inline(always)]
    pub fn chan37(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Use channel 38 to send advertisements"]
    #[inline(always)]
    pub fn chan38(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Use channel 38 to send advertisements"]
    #[inline(always)]
    pub fn chan39(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Use channel 37 to send advertisements"]
    #[inline(always)]
    pub fn chan37(&mut self) -> crate::BitWriter<'_, BLEADVCHMAP_SPEC> {
        <crate::BitWriter<'_, BLEADVCHMAP_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Use channel 38 to send advertisements"]
    #[inline(always)]
    pub fn chan38(&mut self) -> crate::BitWriter<'_, BLEADVCHMAP_SPEC> {
        <crate::BitWriter<'_, BLEADVCHMAP_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Use channel 38 to send advertisements"]
    #[inline(always)]
    pub fn chan39(&mut self) -> crate::BitWriter<'_, BLEADVCHMAP_SPEC> {
        <crate::BitWriter<'_, BLEADVCHMAP_SPEC>>::new(self, 2)
    }
}
#[doc = "`BLEADVCHMAP` register"]
pub struct BLEADVCHMAP_SPEC;
unsafe impl crate::RegisterSpec for BLEADVCHMAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
