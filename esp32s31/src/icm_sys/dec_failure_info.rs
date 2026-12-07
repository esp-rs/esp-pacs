#[doc = "Register `DEC_FAILURE_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEC_FAILURE_INFO` writer"]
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
    pub fn reg_dec_failure_read_first(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_dec_failure_valid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_dec_failure_type(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn reg_dec_failure_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:12"]
    #[inline(always)]
    pub fn reg_dec_failure_mst_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x7f) as u8)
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
    pub fn reg_dec_failure_read_first(&mut self) -> crate::BitWriter<'_, DEC_FAILURE_INFO_SPEC> {
        <crate::BitWriter<'_, DEC_FAILURE_INFO_SPEC>>::new(self, 0)
    }
}
#[doc = "`DEC_FAILURE_INFO` register"]
pub struct DEC_FAILURE_INFO_SPEC;
unsafe impl crate::RegisterSpec for DEC_FAILURE_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
