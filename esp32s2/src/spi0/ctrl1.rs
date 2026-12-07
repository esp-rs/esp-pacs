#[doc = "Register `CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL1` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:13"]
    #[inline(always)]
    pub fn cs_hold_dly_res(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x0fff) as u16)
    }
    #[doc = "Bits 14:25"]
    #[inline(always)]
    pub fn cs_hold_dly(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x0fff) as u16)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn cs_dly_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn cs_dly_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn cs_dly_edge(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:13"]
    #[inline(always)]
    pub fn cs_hold_dly_res(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 12, u16>>::new(self, 2)
    }
    #[doc = "Bits 14:25"]
    #[inline(always)]
    pub fn cs_hold_dly(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 12, u16>>::new(self, 14)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn cs_dly_num(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn cs_dly_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 3> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn cs_dly_edge(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL1` register"]
pub struct CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
