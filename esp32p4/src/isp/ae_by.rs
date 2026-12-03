#[doc = "Register `AE_BY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AE_BY` writer"]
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
    #[doc = "Bits 0:10 - this field configures every block y size"]
    #[inline(always)]
    pub fn ae_y_bsize(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21 - this field configures first block start y address"]
    #[inline(always)]
    pub fn ae_y_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - this field configures every block y size"]
    #[inline(always)]
    pub fn ae_y_bsize(&mut self) -> crate::FieldWriter<'_, AE_BY_SPEC, 11, u16> {
        <crate::FieldWriter<'_, AE_BY_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21 - this field configures first block start y address"]
    #[inline(always)]
    pub fn ae_y_start(&mut self) -> crate::FieldWriter<'_, AE_BY_SPEC, 11, u16> {
        <crate::FieldWriter<'_, AE_BY_SPEC, 11, u16>>::new(self, 11)
    }
}
#[doc = "`AE_BY` register"]
pub struct AE_BY_SPEC;
unsafe impl crate::RegisterSpec for AE_BY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xd8;
}
