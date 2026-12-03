#[doc = "Register `INTERRUPT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERRUPT` writer"]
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
    #[doc = "Bit 0 - RSA interrupt status register. Will read 1 once an operation has completed."]
    #[inline(always)]
    pub fn interrupt(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - RSA interrupt status register. Will read 1 once an operation has completed."]
    #[inline(always)]
    pub fn interrupt(&mut self) -> crate::BitWriter<'_, INTERRUPT_SPEC> {
        <crate::BitWriter<'_, INTERRUPT_SPEC>>::new(self, 0)
    }
}
#[doc = "`INTERRUPT` register"]
pub struct INTERRUPT_SPEC;
unsafe impl crate::RegisterSpec for INTERRUPT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
