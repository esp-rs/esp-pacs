#[doc = "Register `UPDATE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UPDATE_CFG` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable global update for all active registers in MCPWM module.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn global_up_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the generation of global forced update for all active registers in MCPWM module. A toggle (software invert its value) will trigger a global forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP0/1/2_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn global_force_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable update of active registers in PWM operator0. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op0_up_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures the generation of forced update for active registers in PWM operator0. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP0_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op0_force_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable update of active registers in PWM operator1. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op1_up_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures the generation of forced update for active registers in PWM operator1. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP1_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op1_force_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable update of active registers in PWM operator2. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op2_up_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures the generation of forced update for active registers in PWM operator2. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP2_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op2_force_up(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether or not to enable global update for all active registers in MCPWM module.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn global_up_en(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the generation of global forced update for all active registers in MCPWM module. A toggle (software invert its value) will trigger a global forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP0/1/2_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn global_force_up(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable update of active registers in PWM operator0. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op0_up_en(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures the generation of forced update for active registers in PWM operator0. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP0_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op0_force_up(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable update of active registers in PWM operator1. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op1_up_en(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures the generation of forced update for active registers in PWM operator1. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP1_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op1_force_up(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to enable update of active registers in PWM operator2. Valid only when PWM_GLOBAL_UP_EN is set to 1.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op2_up_en(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures the generation of forced update for active registers in PWM operator2. A toggle (software invert its value) will trigger a forced update. Valid only when MCPWM_GLOBAL_UP_EN and MCPWM_OP2_UP_EN are both set to 1."]
    #[inline(always)]
    pub fn op2_force_up(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 7)
    }
}
#[doc = "`UPDATE_CFG` register"]
pub struct UPDATE_CFG_SPEC;
unsafe impl crate::RegisterSpec for UPDATE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x05;
}
