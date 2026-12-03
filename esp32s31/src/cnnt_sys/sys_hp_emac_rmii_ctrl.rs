#[doc = "Register `SYS_HP_EMAC_RMII_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_HP_EMAC_RMII_CTRL` writer"]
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
    pub fn sys_emac_rmii_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sys_emac_rmii_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sys_emac_rmii_pad_out_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn sys_emac_rxtx_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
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
    pub fn sys_emac_rmii_clk_sel(&mut self) -> crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sys_emac_rmii_clk_en(&mut self) -> crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sys_emac_rmii_pad_out_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn sys_emac_rxtx_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, SYS_HP_EMAC_RMII_CTRL_SPEC, 5>>::new(self, 8)
    }
}
#[doc = "`SYS_HP_EMAC_RMII_CTRL` register"]
pub struct SYS_HP_EMAC_RMII_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SYS_HP_EMAC_RMII_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
