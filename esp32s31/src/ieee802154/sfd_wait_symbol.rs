#[doc = "Register `SFD_WAIT_SYMBOL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SFD_WAIT_SYMBOL` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn sfd_wait_symbol_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn sfd_wait_symbol_num(&mut self) -> crate::FieldWriter<'_, SFD_WAIT_SYMBOL_SPEC, 4> {
        <crate::FieldWriter<'_, SFD_WAIT_SYMBOL_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`SFD_WAIT_SYMBOL` register"]
pub struct SFD_WAIT_SYMBOL_SPEC;
unsafe impl crate::RegisterSpec for SFD_WAIT_SYMBOL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
