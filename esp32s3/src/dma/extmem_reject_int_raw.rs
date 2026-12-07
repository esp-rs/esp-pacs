#[doc = "Register `EXTMEM_REJECT_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXTMEM_REJECT_INT_RAW` writer"]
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
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when accessing external RAM is rejected by permission control."]
    #[inline(always)]
    pub fn extmem_reject_int_raw(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when accessing external RAM is rejected by permission control."]
    #[inline(always)]
    pub fn extmem_reject_int_raw(&mut self) -> crate::BitWriter<'_, EXTMEM_REJECT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, EXTMEM_REJECT_INT_RAW_SPEC>>::new(self, 0)
    }
}
#[doc = "`EXTMEM_REJECT_INT_RAW` register"]
pub struct EXTMEM_REJECT_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for EXTMEM_REJECT_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
