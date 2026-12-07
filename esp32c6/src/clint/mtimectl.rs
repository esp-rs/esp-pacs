#[doc = "Register `MTIMECTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MTIMECTL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the CLINT timer counter."]
    #[inline(always)]
    pub fn mtce(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to enable the machine timer interrupt."]
    #[inline(always)]
    pub fn mtie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents the pending status of the machine timer interrupt."]
    #[inline(always)]
    pub fn mtip(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether the machine timer overflows."]
    #[inline(always)]
    pub fn mtof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the CLINT timer counter."]
    #[inline(always)]
    pub fn mtce(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to enable the machine timer interrupt."]
    #[inline(always)]
    pub fn mtie(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - Configures whether the machine timer overflows."]
    #[inline(always)]
    pub fn mtof(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 3)
    }
}
#[doc = "`MTIMECTL` register"]
pub struct MTIMECTL_SPEC;
unsafe impl crate::RegisterSpec for MTIMECTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
