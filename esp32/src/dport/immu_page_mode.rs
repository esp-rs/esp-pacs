#[doc = "Register `IMMU_PAGE_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IMMU_PAGE_MODE` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn internal_sram_immu_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2"]
    #[inline(always)]
    pub fn immu_page_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn internal_sram_immu_ena(&mut self) -> crate::BitWriter<'_, IMMU_PAGE_MODE_SPEC> {
        <crate::BitWriter<'_, IMMU_PAGE_MODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2"]
    #[inline(always)]
    pub fn immu_page_mode(&mut self) -> crate::FieldWriter<'_, IMMU_PAGE_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, IMMU_PAGE_MODE_SPEC, 2>>::new(self, 1)
    }
}
#[doc = "`IMMU_PAGE_MODE` register"]
pub struct IMMU_PAGE_MODE_SPEC;
unsafe impl crate::RegisterSpec for IMMU_PAGE_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
