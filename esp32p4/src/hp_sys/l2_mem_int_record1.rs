#[doc = "Register `L2_MEM_INT_RECORD1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:14 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_err_int_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_one_bit_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_two_bit_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:25 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_err_bit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x01ff) as u16)
    }
    #[doc = "Bit 26 - NA"]
    #[inline(always)]
    pub fn reg_l2_cache_err_bank(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
#[doc = "`L2_MEM_INT_RECORD1` register"]
pub struct L2_MEM_INT_RECORD1_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_INT_RECORD1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
