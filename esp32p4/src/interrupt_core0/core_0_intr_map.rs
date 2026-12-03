#[doc = "Register `CORE_0_INTR_MAP%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_INTR_MAP%s` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn src_pass_in_sec(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn src_in_sec_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn map(&mut self) -> crate::FieldWriter<'_, CORE_0_INTR_MAP_SPEC, 6> {
        <crate::FieldWriter<'_, CORE_0_INTR_MAP_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn src_pass_in_sec(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_MAP_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_MAP_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn src_in_sec_flag(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_MAP_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_MAP_SPEC>>::new(self, 7)
    }
}
#[doc = "`CORE_0_INTR_MAP%s` register"]
pub struct CORE_0_INTR_MAP_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_INTR_MAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
