#[doc = "Register `MISC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MISC_CONF` writer"]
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
    #[doc = "Bit 0 - Set this bit then clear this bit to reset the internal axi_wr FSM."]
    #[inline(always)]
    pub fn axim_rst_wr_inter(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit then clear this bit to reset the internal axi_rd FSM."]
    #[inline(always)]
    pub fn axim_rst_rd_inter(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to disable priority arbitration function."]
    #[inline(always)]
    pub fn arb_pri_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1'h1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit then clear this bit to reset the internal axi_wr FSM."]
    #[inline(always)]
    pub fn axim_rst_wr_inter(&mut self) -> crate::BitWriter<'_, MISC_CONF_SPEC> {
        <crate::BitWriter<'_, MISC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit then clear this bit to reset the internal axi_rd FSM."]
    #[inline(always)]
    pub fn axim_rst_rd_inter(&mut self) -> crate::BitWriter<'_, MISC_CONF_SPEC> {
        <crate::BitWriter<'_, MISC_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - Set this bit to disable priority arbitration function."]
    #[inline(always)]
    pub fn arb_pri_dis(&mut self) -> crate::BitWriter<'_, MISC_CONF_SPEC> {
        <crate::BitWriter<'_, MISC_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1'h1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, MISC_CONF_SPEC> {
        <crate::BitWriter<'_, MISC_CONF_SPEC>>::new(self, 4)
    }
}
#[doc = "`MISC_CONF` register"]
pub struct MISC_CONF_SPEC;
unsafe impl crate::RegisterSpec for MISC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
