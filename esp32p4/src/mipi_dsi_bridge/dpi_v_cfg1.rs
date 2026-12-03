#[doc = "Register `DPI_V_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_V_CFG1` writer"]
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
    #[doc = "Bits 0:11 - this field configures the length between vsync and valid line (by line) for dpi output"]
    #[inline(always)]
    pub fn vbank(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures the length of vsync (by line) for dpi output"]
    #[inline(always)]
    pub fn vsync(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:11 - this field configures the length between vsync and valid line (by line) for dpi output"]
    #[inline(always)]
    pub fn vbank(&mut self) -> crate::FieldWriter<'_, DPI_V_CFG1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DPI_V_CFG1_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures the length of vsync (by line) for dpi output"]
    #[inline(always)]
    pub fn vsync(&mut self) -> crate::FieldWriter<'_, DPI_V_CFG1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DPI_V_CFG1_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`DPI_V_CFG1` register"]
pub struct DPI_V_CFG1_SPEC;
unsafe impl crate::RegisterSpec for DPI_V_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0002_0021;
}
