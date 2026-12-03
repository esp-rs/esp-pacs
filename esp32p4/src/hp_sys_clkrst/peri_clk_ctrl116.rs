#[doc = "Register `PERI_CLK_CTRL116` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL116` writer"]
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
    #[doc = "Bits 0:2 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
    #[doc = "Bits 12:19 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:23 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8>>::new(self, 4)
    }
    #[doc = "Bits 12:19 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:23 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3>>::new(self, 21)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 24)
    }
}
#[doc = "`PERI_CLK_CTRL116` register"]
pub struct PERI_CLK_CTRL116_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL116_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0110_0008;
}
