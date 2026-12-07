#[doc = "Register `GAMMA_BY1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GAMMA_BY1` writer"]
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
    #[doc = "Bits 0:7 - this field configures the point 3 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y03(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the point 2 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y02(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures the point 1 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y01(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures the point 0 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y00(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - this field configures the point 3 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y03(&mut self) -> crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the point 2 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y02(&mut self) -> crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures the point 1 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y01(&mut self) -> crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures the point 0 of Y-axis of b channel gamma curve"]
    #[inline(always)]
    pub fn gamma_b_y00(&mut self) -> crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8> {
        <crate::FieldWriter<'_, GAMMA_BY1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`GAMMA_BY1` register"]
pub struct GAMMA_BY1_SPEC;
unsafe impl crate::RegisterSpec for GAMMA_BY1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1020_3040;
}
