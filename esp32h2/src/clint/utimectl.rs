#[doc = "Register `UTIMECTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UTIMECTL` writer"]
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
    #[doc = "Bit 1 - Write 1 to enable the user timer interrupt."]
    #[inline(always)]
    pub fn utie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents the pending status of the user timer interrupt."]
    #[inline(always)]
    pub fn utip(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether the user timer overflows."]
    #[inline(always)]
    pub fn utof(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - Write 1 to enable the user timer interrupt."]
    #[inline(always)]
    pub fn utie(&mut self) -> crate::BitWriter<'_, UTIMECTL_SPEC> {
        <crate::BitWriter<'_, UTIMECTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - Configures whether the user timer overflows."]
    #[inline(always)]
    pub fn utof(&mut self) -> crate::BitWriter<'_, UTIMECTL_SPEC> {
        <crate::BitWriter<'_, UTIMECTL_SPEC>>::new(self, 3)
    }
}
#[doc = "`UTIMECTL` register"]
pub struct UTIMECTL_SPEC;
unsafe impl crate::RegisterSpec for UTIMECTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
