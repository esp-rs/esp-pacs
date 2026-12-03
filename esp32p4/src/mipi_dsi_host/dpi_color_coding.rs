#[doc = "Register `DPI_COLOR_CODING` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_COLOR_CODING` writer"]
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
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn dpi_color_coding(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn loosely18_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn dpi_color_coding(&mut self) -> crate::FieldWriter<'_, DPI_COLOR_CODING_SPEC, 4> {
        <crate::FieldWriter<'_, DPI_COLOR_CODING_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn loosely18_en(&mut self) -> crate::BitWriter<'_, DPI_COLOR_CODING_SPEC> {
        <crate::BitWriter<'_, DPI_COLOR_CODING_SPEC>>::new(self, 8)
    }
}
#[doc = "`DPI_COLOR_CODING` register"]
pub struct DPI_COLOR_CODING_SPEC;
unsafe impl crate::RegisterSpec for DPI_COLOR_CODING_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
