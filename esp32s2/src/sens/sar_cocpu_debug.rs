#[doc = "Register `SAR_COCPU_DEBUG` reader"]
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
    #[doc = "Bits 0:12 - ULP-RISCV Program counter"]
    #[inline(always)]
    pub fn cocpu_pc(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bit 13 - ULP-RISCV memory valid output"]
    #[inline(always)]
    pub fn cocpu_mem_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - ULP-RISCV memory ready input"]
    #[inline(always)]
    pub fn cocpu_mem_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:18 - ULP-RISCV memory write enable output"]
    #[inline(always)]
    pub fn cocpu_mem_wen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bits 19:31 - ULP-RISCV memory address output"]
    #[inline(always)]
    pub fn cocpu_mem_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x1fff) as u16)
    }
}
#[doc = "`SAR_COCPU_DEBUG` register"]
pub struct SAR_COCPU_DEBUG_SPEC;
unsafe impl crate::RegisterSpec for SAR_COCPU_DEBUG_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
