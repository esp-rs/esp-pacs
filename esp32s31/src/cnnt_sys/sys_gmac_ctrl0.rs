#[doc = "Register `SYS_GMAC_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_GMAC_CTRL0` writer"]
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
    pub fn sys_ptp_pps(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sys_sbd_flowctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn sys_phy_intf_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn sys_gmac_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn sys_gmac_rst_clk_tx_n(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn sys_gmac_rst_clk_rx_n(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn sys_gmac_cactive(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sys_gmac_csysack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sys_gmac_csysreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn sys_gmac_apb_postw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sys_gmac_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sys_sbd_flowctrl(&mut self) -> crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn sys_phy_intf_sel(&mut self) -> crate::FieldWriter<'_, SYS_GMAC_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, SYS_GMAC_CTRL0_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn sys_gmac_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sys_gmac_csysreq(&mut self) -> crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn sys_gmac_apb_postw_en(&mut self) -> crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC> {
        <crate::BitWriter<'_, SYS_GMAC_CTRL0_SPEC>>::new(self, 11)
    }
}
#[doc = "`SYS_GMAC_CTRL0` register"]
pub struct SYS_GMAC_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for SYS_GMAC_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1000;
}
