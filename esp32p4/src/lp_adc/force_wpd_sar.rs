#[doc = "Register `FORCE_WPD_SAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FORCE_WPD_SAR` writer"]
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
    #[doc = "Bits 0:1 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar1(&mut self) -> crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2> {
        <crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar2(&mut self) -> crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2> {
        <crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`FORCE_WPD_SAR` register"]
pub struct FORCE_WPD_SAR_SPEC;
unsafe impl crate::RegisterSpec for FORCE_WPD_SAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
