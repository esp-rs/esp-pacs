#[doc = "Register `HIST_OFFS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_OFFS` writer"]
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
    #[doc = "Bits 0:11 - this field configures y coordinate of first window"]
    #[inline(always)]
    pub fn hist_y_offs(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures x coordinate of first window"]
    #[inline(always)]
    pub fn hist_x_offs(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:11 - this field configures y coordinate of first window"]
    #[inline(always)]
    pub fn hist_y_offs(&mut self) -> crate::FieldWriter<'_, HIST_OFFS_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HIST_OFFS_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures x coordinate of first window"]
    #[inline(always)]
    pub fn hist_x_offs(&mut self) -> crate::FieldWriter<'_, HIST_OFFS_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HIST_OFFS_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`HIST_OFFS` register"]
pub struct HIST_OFFS_SPEC;
unsafe impl crate::RegisterSpec for HIST_OFFS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
