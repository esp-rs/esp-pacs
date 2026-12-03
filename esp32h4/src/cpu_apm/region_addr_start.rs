#[doc = "Register `REGION%s_ADDR_START` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION%s_ADDR_START` writer"]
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
    #[doc = "Bits 0:12 - Low 12 bit, start address of region %s."]
    #[inline(always)]
    pub fn l(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 13:24 - Configures start address of region %s."]
    #[inline(always)]
    pub fn region_addr_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0x0fff) as u16)
    }
    #[doc = "Bits 25:31 - High 13 bit, start address of region %s."]
    #[inline(always)]
    pub fn h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 13:24 - Configures start address of region %s."]
    #[inline(always)]
    pub fn region_addr_start(&mut self) -> crate::FieldWriter<'_, REGION_ADDR_START_SPEC, 12, u16> {
        <crate::FieldWriter<'_, REGION_ADDR_START_SPEC, 12, u16>>::new(self, 13)
    }
}
#[doc = "`REGION%s_ADDR_START` register"]
pub struct REGION_ADDR_START_SPEC;
unsafe impl crate::RegisterSpec for REGION_ADDR_START_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0000;
}
