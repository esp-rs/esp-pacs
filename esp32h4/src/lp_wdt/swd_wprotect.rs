#[doc = "Register `SWD_WPROTECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWD_WPROTECT` writer"]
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
    #[doc = "Bits 0:31 - Configure this field to lock or unlock SWD`s configuration registers.\\\\0x50D83AA1: unlock the RWDT configuration registers.\\\\ Others value: Lock the RWDT configuration register which can`t be modified by software."]
    #[inline(always)]
    pub fn swd_wkey(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configure this field to lock or unlock SWD`s configuration registers.\\\\0x50D83AA1: unlock the RWDT configuration registers.\\\\ Others value: Lock the RWDT configuration register which can`t be modified by software."]
    #[inline(always)]
    pub fn swd_wkey(&mut self) -> crate::FieldWriter<'_, SWD_WPROTECT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SWD_WPROTECT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SWD_WPROTECT` register"]
pub struct SWD_WPROTECT_SPEC;
unsafe impl crate::RegisterSpec for SWD_WPROTECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
