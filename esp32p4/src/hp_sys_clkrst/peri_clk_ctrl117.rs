#[doc = "Register `PERI_CLK_CTRL117` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL117` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_mst_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_mst_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_mst_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_mst_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL117_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL117_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL117_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL117_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL117_SPEC, 8>>::new(self, 20)
    }
}
#[doc = "`PERI_CLK_CTRL117` register"]
pub struct PERI_CLK_CTRL117_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL117_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0000;
}
