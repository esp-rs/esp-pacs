#[doc = "Register `L2_MEM_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_MEM_INT_RAW` writer"]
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
    #[doc = "Bit 0 - intr triggered when two bit error detected and corrected from ecc"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - intr triggered when access addr exceeds 0xff9ffff at bypass mode or exceeds 0xff80000 at l2cache 128kb mode or exceeds 0xff60000 at l2cache 256kb mode"]
    #[inline(always)]
    pub fn reg_l2_mem_exceed_addr_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - intr triggered when err response occurs"]
    #[inline(always)]
    pub fn reg_l2_mem_err_resp_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - intr triggered when two bit error detected and corrected from ecc"]
    #[inline(always)]
    pub fn reg_l2_mem_ecc_err_int_raw(&mut self) -> crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - intr triggered when access addr exceeds 0xff9ffff at bypass mode or exceeds 0xff80000 at l2cache 128kb mode or exceeds 0xff60000 at l2cache 256kb mode"]
    #[inline(always)]
    pub fn reg_l2_mem_exceed_addr_int_raw(&mut self) -> crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - intr triggered when err response occurs"]
    #[inline(always)]
    pub fn reg_l2_mem_err_resp_int_raw(&mut self) -> crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC> {
        <crate::BitWriter<'_, L2_MEM_INT_RAW_SPEC>>::new(self, 2)
    }
}
#[doc = "`L2_MEM_INT_RAW` register"]
pub struct L2_MEM_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
