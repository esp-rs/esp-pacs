#[doc = "Register `L2_MEM_INT_RECORD0` reader"]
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
    #[doc = "Bits 0:20 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_exceed_addr_int_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
    #[doc = "Bit 21 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_exceed_addr_int_we(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:24 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_exceed_addr_int_master(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
}
#[doc = "`L2_MEM_INT_RECORD0` register"]
pub struct L2_MEM_INT_RECORD0_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_INT_RECORD0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
