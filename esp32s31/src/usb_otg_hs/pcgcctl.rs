#[doc = "Register `PCGCCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PCGCCTL` writer"]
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
    #[doc = "Bit 0 - Stop Pclk (StopPclk) - The application sets this bit to stop the PHY clock (phy_clk) when the USB is suspended, the session is not valid, or the device is disconnected. - The application clears this bit when the USB is resumed or a new session starts."]
    #[inline(always)]
    pub fn stoppclk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Gate Hclk (GateHclk) - The application sets this bit to gate hclk to modules other than the AHB Slave and Master and wakeup logic when the USB is suspended or the session is not valid. - The application clears this bit when the USB is resumed or a new session starts."]
    #[inline(always)]
    pub fn gatehclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Power Clamp (PwrClmp) This bit is valid only in Partial Power-Down mode - The application sets this bit before the power is turned off to clamp the signals between the power-on modules and the power-off modules. - The application clears the bit to disable the clamping before the power is turned on."]
    #[inline(always)]
    pub fn pwrclmp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reset Power-Down Modules (RstPdwnModule) This bit is valid only in Partial Power-Down mode. - The application sets this bit when the power is turned off. - The application clears this bit after the power is turned on and the PHY clock is up. Note: The R/W of all core registers are possible only when this bit is set to 1b0."]
    #[inline(always)]
    pub fn rstpdwnmodule(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - PHY In Sleep Indicates that the PHY is in Sleep State."]
    #[inline(always)]
    pub fn physleep(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - L1 Deep Sleep Indicates that the PHY is in deep sleep when in L1 state."]
    #[inline(always)]
    pub fn l1suspended(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reset after suspend Applicable in Partial power-down mode In partial power-down mode of operation, this bit needs to be set in host mode before clamp is removed if the host needs to issue reset after suspend. If this bit is not set, then the host issues resume after suspend. This bit is not applicable in device mode and non-partial power-down mode. In Hibernation mode, this bit needs to be set at RESTORE_POINT before PCGCCTL.EssRegRestored is set. In this case, PCGCCTL.restore_mode needs to be set to wait_restore."]
    #[inline(always)]
    pub fn resetaftersusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Stop Pclk (StopPclk) - The application sets this bit to stop the PHY clock (phy_clk) when the USB is suspended, the session is not valid, or the device is disconnected. - The application clears this bit when the USB is resumed or a new session starts."]
    #[inline(always)]
    pub fn stoppclk(&mut self) -> crate::BitWriter<'_, PCGCCTL_SPEC> {
        <crate::BitWriter<'_, PCGCCTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Gate Hclk (GateHclk) - The application sets this bit to gate hclk to modules other than the AHB Slave and Master and wakeup logic when the USB is suspended or the session is not valid. - The application clears this bit when the USB is resumed or a new session starts."]
    #[inline(always)]
    pub fn gatehclk(&mut self) -> crate::BitWriter<'_, PCGCCTL_SPEC> {
        <crate::BitWriter<'_, PCGCCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Power Clamp (PwrClmp) This bit is valid only in Partial Power-Down mode - The application sets this bit before the power is turned off to clamp the signals between the power-on modules and the power-off modules. - The application clears the bit to disable the clamping before the power is turned on."]
    #[inline(always)]
    pub fn pwrclmp(&mut self) -> crate::BitWriter<'_, PCGCCTL_SPEC> {
        <crate::BitWriter<'_, PCGCCTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reset Power-Down Modules (RstPdwnModule) This bit is valid only in Partial Power-Down mode. - The application sets this bit when the power is turned off. - The application clears this bit after the power is turned on and the PHY clock is up. Note: The R/W of all core registers are possible only when this bit is set to 1b0."]
    #[inline(always)]
    pub fn rstpdwnmodule(&mut self) -> crate::BitWriter<'_, PCGCCTL_SPEC> {
        <crate::BitWriter<'_, PCGCCTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - Reset after suspend Applicable in Partial power-down mode In partial power-down mode of operation, this bit needs to be set in host mode before clamp is removed if the host needs to issue reset after suspend. If this bit is not set, then the host issues resume after suspend. This bit is not applicable in device mode and non-partial power-down mode. In Hibernation mode, this bit needs to be set at RESTORE_POINT before PCGCCTL.EssRegRestored is set. In this case, PCGCCTL.restore_mode needs to be set to wait_restore."]
    #[inline(always)]
    pub fn resetaftersusp(&mut self) -> crate::BitWriter<'_, PCGCCTL_SPEC> {
        <crate::BitWriter<'_, PCGCCTL_SPEC>>::new(self, 8)
    }
}
#[doc = "`PCGCCTL` register"]
pub struct PCGCCTL_SPEC;
unsafe impl crate::RegisterSpec for PCGCCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
