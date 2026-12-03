#[doc = "Register `APPWR_CLK_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APPWR_CLK_CFG` writer"]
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
    #[doc = "Bits 0:1 - cpu clk mode config register for apsys"]
    #[inline(always)]
    pub fn cpu_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - top clk mode config register for apsys"]
    #[inline(always)]
    pub fn top_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - cnnt clk mode config register for apsys"]
    #[inline(always)]
    pub fn cnnt_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - hpalive clk mode config register for apsys"]
    #[inline(always)]
    pub fn hpalive_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - mem_0 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_0_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - mem_1 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_1_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - mem_2 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_2_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - mem_3 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_3_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - cpu clk mode config register for apsys"]
    #[inline(always)]
    pub fn cpu_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - top clk mode config register for apsys"]
    #[inline(always)]
    pub fn top_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - cnnt clk mode config register for apsys"]
    #[inline(always)]
    pub fn cnnt_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - hpalive clk mode config register for apsys"]
    #[inline(always)]
    pub fn hpalive_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - mem_0 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_0_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - mem_1 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_1_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - mem_2 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_2_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - mem_3 clk mode config register for apsys"]
    #[inline(always)]
    pub fn mem_3_clk_mode(&mut self) -> crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, APPWR_CLK_CFG_SPEC, 2>>::new(self, 14)
    }
}
#[doc = "`APPWR_CLK_CFG` register"]
pub struct APPWR_CLK_CFG_SPEC;
unsafe impl crate::RegisterSpec for APPWR_CLK_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff;
}
