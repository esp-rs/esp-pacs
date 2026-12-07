#[doc = "Register `GAMMA_GY4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GAMMA_GY4` writer"]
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
    #[doc = "Bits 0:7 - this field configures the point 15 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0f(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the point 14 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0e(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures the point 13 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0d(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures the point 12 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0c(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - this field configures the point 15 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0f(&mut self) -> crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the point 14 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0e(&mut self) -> crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures the point 13 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0d(&mut self) -> crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures the point 12 of Y-axis of g channel gamma curve"]
    #[inline(always)]
    pub fn gamma_g_y0c(&mut self) -> crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_GY4_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`GAMMA_GY4` register"]
pub struct GAMMA_GY4_SPEC;
unsafe impl crate::RegisterSpec for GAMMA_GY4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xd0e0_f0ff;
}
