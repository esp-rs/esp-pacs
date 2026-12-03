#[doc = "Register `MSPI_DIV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MSPI_DIV` writer"]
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
    #[doc = "Bits 0:2 - MSPI ref div value"]
    #[inline(always)]
    pub fn mspi_ref_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:7 - MSPI fb div value"]
    #[inline(always)]
    pub fn mspi_fb_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bit 8 - MSPI chgp_dcur value"]
    #[inline(always)]
    pub fn mspi_chgp_dcur(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - MSPI lf_res value"]
    #[inline(always)]
    pub fn mspi_lf_res(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - MSPI ref div value"]
    #[inline(always)]
    pub fn mspi_ref_div(&mut self) -> crate::FieldWriter<'_, MSPI_DIV_SPEC, 3> {
        <crate::FieldWriter<'_, MSPI_DIV_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:7 - MSPI fb div value"]
    #[inline(always)]
    pub fn mspi_fb_div(&mut self) -> crate::FieldWriter<'_, MSPI_DIV_SPEC, 5> {
        <crate::FieldWriter<'_, MSPI_DIV_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bit 8 - MSPI chgp_dcur value"]
    #[inline(always)]
    pub fn mspi_chgp_dcur(&mut self) -> crate::BitWriter<'_, MSPI_DIV_SPEC> {
        <crate::BitWriter<'_, MSPI_DIV_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - MSPI lf_res value"]
    #[inline(always)]
    pub fn mspi_lf_res(&mut self) -> crate::BitWriter<'_, MSPI_DIV_SPEC> {
        <crate::BitWriter<'_, MSPI_DIV_SPEC>>::new(self, 9)
    }
}
#[doc = "`MSPI_DIV` register"]
pub struct MSPI_DIV_SPEC;
unsafe impl crate::RegisterSpec for MSPI_DIV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc1;
}
