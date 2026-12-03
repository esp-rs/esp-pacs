#[doc = "Register `MEM_PVT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_PVT` writer"]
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
    #[doc = "Bits 0:3 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_path_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 5 - ******* Description ***********"]
    #[inline(always)]
    pub fn monitor_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:21 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_timing_err_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0xffff) as u16)
    }
    #[doc = "Bits 22:23 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_vt_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_path_len(&mut self) -> crate::FieldWriter<'_, MEM_PVT_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_PVT_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 4 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_err_cnt_clr(&mut self) -> crate::BitWriter<'_, MEM_PVT_SPEC> {
        <crate::BitWriter<'_, MEM_PVT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - ******* Description ***********"]
    #[inline(always)]
    pub fn monitor_en(&mut self) -> crate::BitWriter<'_, MEM_PVT_SPEC> {
        <crate::BitWriter<'_, MEM_PVT_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 22:23 - ******* Description ***********"]
    #[inline(always)]
    pub fn mem_vt_sel(&mut self) -> crate::FieldWriter<'_, MEM_PVT_SPEC, 2> {
        <crate::FieldWriter<'_, MEM_PVT_SPEC, 2>>::new(self, 22)
    }
}
#[doc = "`MEM_PVT` register"]
pub struct MEM_PVT_SPEC;
unsafe impl crate::RegisterSpec for MEM_PVT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
