#[doc = "Register `HIST_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_SIZE` writer"]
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
    #[doc = "Bits 0:8 - this field configures y direction size of subwindow"]
    #[inline(always)]
    pub fn hist_y_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 16:24 - this field configures x direction size of subwindow"]
    #[inline(always)]
    pub fn hist_x_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - this field configures y direction size of subwindow"]
    #[inline(always)]
    pub fn hist_y_size(&mut self) -> crate::FieldWriter<'_, HIST_SIZE_SPEC, 9, u16> {
        <crate::FieldWriter<'_, HIST_SIZE_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:24 - this field configures x direction size of subwindow"]
    #[inline(always)]
    pub fn hist_x_size(&mut self) -> crate::FieldWriter<'_, HIST_SIZE_SPEC, 9, u16> {
        <crate::FieldWriter<'_, HIST_SIZE_SPEC, 9, u16>>::new(self, 16)
    }
}
#[doc = "`HIST_SIZE` register"]
pub struct HIST_SIZE_SPEC;
unsafe impl crate::RegisterSpec for HIST_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0012_0020;
}
