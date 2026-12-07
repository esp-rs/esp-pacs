#[doc = "Register `GAMMA_RY3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GAMMA_RY3` writer"]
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
    #[doc = "Bits 0:7 - this field configures the point 11 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y0b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the point 10 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y0a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures the point 9 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y09(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures the point 8 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y08(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures the point 11 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y0b(&mut self) -> crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the point 10 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y0a(&mut self) -> crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures the point 9 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y09(&mut self) -> crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures the point 8 of Y-axis of r channel gamma curve"]
    #[inline(always)]
    pub fn gamma_r_y08(&mut self) -> crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_RY3_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`GAMMA_RY3` register"]
pub struct GAMMA_RY3_SPEC;
unsafe impl crate::RegisterSpec for GAMMA_RY3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x90a0_b0c0;
}
