#[doc = "Register `DPI_H_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_H_CFG0` writer"]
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
    #[doc = "Bits 0:11 - this field configures the total length of one line (by pixel num) for dpi output, must meet: reg_htotal > reg_hdisp+reg_hsync+reg_hbank"]
    #[inline(always)]
    pub fn htotal(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures the length of valid pixel data (by pixel num) for dpi output"]
    #[inline(always)]
    pub fn hdisp(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - this field configures the total length of one line (by pixel num) for dpi output, must meet: reg_htotal > reg_hdisp+reg_hsync+reg_hbank"]
    #[inline(always)]
    pub fn htotal(&mut self) -> crate::FieldWriter<'_, DPI_H_CFG0_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DPI_H_CFG0_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures the length of valid pixel data (by pixel num) for dpi output"]
    #[inline(always)]
    pub fn hdisp(&mut self) -> crate::FieldWriter<'_, DPI_H_CFG0_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DPI_H_CFG0_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`DPI_H_CFG0` register"]
pub struct DPI_H_CFG0_SPEC;
unsafe impl crate::RegisterSpec for DPI_H_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0280_0320;
}
