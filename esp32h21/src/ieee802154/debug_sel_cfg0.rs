#[doc = "Register `DEBUG_SEL_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_SEL_CFG0` writer"]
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
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn debug_field0_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn debug_field1_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn debug_field2_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn debug_field3_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn debug_field0_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn debug_field1_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5>>::new(self, 8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn debug_field2_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5>>::new(self, 16)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn debug_field3_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, DEBUG_SEL_CFG0_SPEC, 5>>::new(self, 24)
    }
}
#[doc = "`DEBUG_SEL_CFG0` register"]
pub struct DEBUG_SEL_CFG0_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_SEL_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
