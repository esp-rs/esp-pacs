#[doc = "Register `CNTL_DBG_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNTL_DBG_SEL` writer"]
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
    #[doc = "Bit 1 - Need add desc"]
    #[inline(always)]
    pub fn debug_12m_no_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6 - Need add desc"]
    #[inline(always)]
    pub fn debug_bit_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
    #[doc = "Bits 7:11 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:16 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bits 17:21 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Need add desc"]
    #[inline(always)]
    pub fn debug_12m_no_gating(&mut self) -> crate::BitWriter<'_, CNTL_DBG_SEL_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_SEL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:6 - Need add desc"]
    #[inline(always)]
    pub fn debug_bit_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 2)
    }
    #[doc = "Bits 7:11 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel0(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 7)
    }
    #[doc = "Bits 12:16 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel1(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 12)
    }
    #[doc = "Bits 17:21 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel2(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:26 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel3(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 22)
    }
    #[doc = "Bits 27:31 - Need add desc"]
    #[inline(always)]
    pub fn debug_sel4(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, CNTL_DBG_SEL_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`CNTL_DBG_SEL` register"]
pub struct CNTL_DBG_SEL_SPEC;
unsafe impl crate::RegisterSpec for CNTL_DBG_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
