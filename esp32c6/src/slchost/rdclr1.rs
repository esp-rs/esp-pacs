#[doc = "Register `RDCLR1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RDCLR1` writer"]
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
    #[doc = "Bits 0:8 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_slc1_bit7_clraddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_slc1_bit6_clraddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_slc1_bit7_clraddr(&mut self) -> crate::FieldWriter<'_, RDCLR1_SPEC, 9, u16> {
        <crate::FieldWriter<'_, RDCLR1_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_slc1_bit6_clraddr(&mut self) -> crate::FieldWriter<'_, RDCLR1_SPEC, 9, u16> {
        <crate::FieldWriter<'_, RDCLR1_SPEC, 9, u16>>::new(self, 9)
    }
}
#[doc = "`RDCLR1` register"]
pub struct RDCLR1_SPEC;
unsafe impl crate::RegisterSpec for RDCLR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_c1e0;
}
