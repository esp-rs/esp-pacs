#[doc = "Register `DEBUG_SEL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_SEL0` writer"]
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
    #[doc = "Bits 0:6 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 14:20 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x7f) as u8)
    }
    #[doc = "Bits 21:27 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel0(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel1(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7>>::new(self, 7)
    }
    #[doc = "Bits 14:20 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel2(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7>>::new(self, 14)
    }
    #[doc = "Bits 21:27 - need des"]
    #[inline(always)]
    pub fn lp_debug_sel3(&mut self) -> crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DEBUG_SEL0_SPEC, 7>>::new(self, 21)
    }
}
#[doc = "`DEBUG_SEL0` register"]
pub struct DEBUG_SEL0_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_SEL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
