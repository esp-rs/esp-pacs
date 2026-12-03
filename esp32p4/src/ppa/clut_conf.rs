#[doc = "Register `CLUT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLUT_CONF` writer"]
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
    #[doc = "Bit 0 - 1'b0: fifo mode to wr/rd clut0/clut1 RAM through register PPA_SR_CLUT_DATA_REG/PPA_BLEND0_CLUT_DATA_REG/PPA_BLEND1_CLUT_DATA_REG. 1'b1: memory mode to wr/rd sr/blend0/blend1 clut RAM. The bit 11 and 10 of the waddr should be 01 to access sr clut and should be 10 to access blend0 clut and should be 11 to access blend 1 clut in memory mode."]
    #[inline(always)]
    pub fn apb_fifo_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset BLEND0 CLUT."]
    #[inline(always)]
    pub fn blend0_clut_mem_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset BLEND1 CLUT."]
    #[inline(always)]
    pub fn blend1_clut_mem_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to reset the read address of BLEND0 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend0_clut_mem_rdaddr_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write 1 then write 0 to reset the read address of BLEND1 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend1_clut_mem_rdaddr_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1: force power down BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1: force power up BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1: Force clock on for BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_clk_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1'b0: fifo mode to wr/rd clut0/clut1 RAM through register PPA_SR_CLUT_DATA_REG/PPA_BLEND0_CLUT_DATA_REG/PPA_BLEND1_CLUT_DATA_REG. 1'b1: memory mode to wr/rd sr/blend0/blend1 clut RAM. The bit 11 and 10 of the waddr should be 01 to access sr clut and should be 10 to access blend0 clut and should be 11 to access blend 1 clut in memory mode."]
    #[inline(always)]
    pub fn apb_fifo_mask(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset BLEND0 CLUT."]
    #[inline(always)]
    pub fn blend0_clut_mem_rst(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset BLEND1 CLUT."]
    #[inline(always)]
    pub fn blend1_clut_mem_rst(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to reset the read address of BLEND0 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend0_clut_mem_rdaddr_rst(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 then write 0 to reset the read address of BLEND1 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend1_clut_mem_rdaddr_rst(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - 1: force power down BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_force_pd(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - 1: force power up BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_force_pu(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1: Force clock on for BLEND CLUT memory."]
    #[inline(always)]
    pub fn blend0_clut_mem_clk_ena(&mut self) -> crate::BitWriter<'_, CLUT_CONF_SPEC> {
        <crate::BitWriter<'_, CLUT_CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`CLUT_CONF` register"]
pub struct CLUT_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLUT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
