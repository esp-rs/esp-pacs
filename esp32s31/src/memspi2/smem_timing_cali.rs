#[doc = "Register `SMEM_TIMING_CALI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_TIMING_CALI` writer"]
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
    pub fn timing_clk_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timing_cali(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn extra_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dll_timing_cali(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 7:8"]
    #[inline(always)]
    pub fn dqs0_270_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10"]
    #[inline(always)]
    pub fn dqs0_90_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn dqs1_270_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn dqs1_90_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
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
    pub fn timing_clk_ena(&mut self) -> crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timing_cali(&mut self) -> crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn extra_dummy_cyclelen(&mut self) -> crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 3> {
        <crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dll_timing_cali(&mut self) -> crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SMEM_TIMING_CALI_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 7:8"]
    #[inline(always)]
    pub fn dqs0_270_sel(&mut self) -> crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 9:10"]
    #[inline(always)]
    pub fn dqs0_90_sel(&mut self) -> crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn dqs1_270_sel(&mut self) -> crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn dqs1_90_sel(&mut self) -> crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_TIMING_CALI_SPEC, 2>>::new(self, 13)
    }
}
#[doc = "`SMEM_TIMING_CALI` register"]
pub struct SMEM_TIMING_CALI_SPEC;
unsafe impl crate::RegisterSpec for SMEM_TIMING_CALI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2a81;
}
