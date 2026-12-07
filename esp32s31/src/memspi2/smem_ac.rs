#[doc = "Register `SMEM_AC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_AC` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cs_setup(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cs_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6"]
    #[inline(always)]
    pub fn cs_setup_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
    #[doc = "Bits 7:11"]
    #[inline(always)]
    pub fn cs_hold_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ecc_cs_hold_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ecc_skip_page_corner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ecc_16to18_byte_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 25:30"]
    #[inline(always)]
    pub fn cs_hold_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x3f) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn split_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cs_setup(&mut self) -> crate::BitWriter<'_, SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SMEM_AC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cs_hold(&mut self) -> crate::BitWriter<'_, SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SMEM_AC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:6"]
    #[inline(always)]
    pub fn cs_setup_time(&mut self) -> crate::FieldWriter<'_, SMEM_AC_SPEC, 5> {
        <crate::FieldWriter<'_, SMEM_AC_SPEC, 5>>::new(self, 2)
    }
    #[doc = "Bits 7:11"]
    #[inline(always)]
    pub fn cs_hold_time(&mut self) -> crate::FieldWriter<'_, SMEM_AC_SPEC, 5> {
        <crate::FieldWriter<'_, SMEM_AC_SPEC, 5>>::new(self, 7)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ecc_cs_hold_time(&mut self) -> crate::FieldWriter<'_, SMEM_AC_SPEC, 3> {
        <crate::FieldWriter<'_, SMEM_AC_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ecc_skip_page_corner(&mut self) -> crate::BitWriter<'_, SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SMEM_AC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ecc_16to18_byte_en(&mut self) -> crate::BitWriter<'_, SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SMEM_AC_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 25:30"]
    #[inline(always)]
    pub fn cs_hold_delay(&mut self) -> crate::FieldWriter<'_, SMEM_AC_SPEC, 6> {
        <crate::FieldWriter<'_, SMEM_AC_SPEC, 6>>::new(self, 25)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn split_trans_en(&mut self) -> crate::BitWriter<'_, SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SMEM_AC_SPEC>>::new(self, 31)
    }
}
#[doc = "`SMEM_AC` register"]
pub struct SMEM_AC_SPEC;
unsafe impl crate::RegisterSpec for SMEM_AC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb084;
}
