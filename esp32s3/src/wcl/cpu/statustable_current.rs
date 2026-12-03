#[doc = "Register `STATUSTABLE_CURRENT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `STATUSTABLE_CURRENT` writer"]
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
    #[doc = "Bits 1:13 - This field is used to quickly read and rewrite the current field of all STATUSTABLE registers,for example,bit 1 represents the current field of STATUSTABLE1,bit2 represents the current field of STATUSTABLE2"]
    #[inline(always)]
    pub fn statustable_current(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 1:13 - This field is used to quickly read and rewrite the current field of all STATUSTABLE registers,for example,bit 1 represents the current field of STATUSTABLE1,bit2 represents the current field of STATUSTABLE2"]
    #[inline(always)]
    pub fn statustable_current(
        &mut self,
    ) -> crate::FieldWriter<'_, STATUSTABLE_CURRENT_SPEC, 13, u16> {
        <crate::FieldWriter<'_, STATUSTABLE_CURRENT_SPEC, 13, u16>>::new(self, 1)
    }
}
#[doc = "`STATUSTABLE_CURRENT` register"]
pub struct STATUSTABLE_CURRENT_SPEC;
unsafe impl crate::RegisterSpec for STATUSTABLE_CURRENT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
