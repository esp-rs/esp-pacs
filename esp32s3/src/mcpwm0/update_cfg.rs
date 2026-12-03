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
    #[doc = "Bit 0 - The global enable of update of all active registers in MCPWM module"]
    #[inline(always)]
    pub fn global_up_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - a toggle (software invert its value) will trigger a forced update of all active registers in MCPWM module"]
    #[inline(always)]
    pub fn global_force_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "When set and PWM_GLOBAL_UP_EN is set, update of active registers in PWM operator (0-2) are enabled"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn op_up_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 2 + 2)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "When set and PWM_GLOBAL_UP_EN is set, update of active registers in PWM operator (0-2) are enabled"]
    #[inline(always)]
    pub fn op_up_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 2, 2, 1, 3)
    }
    #[doc = "A toggle (software invert its value) will trigger a forced update of active registers in PWM operator (0-2)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_FORCE_UP` field.</div>"]
    #[inline(always)]
    pub fn op_force_up(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 2 + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "A toggle (software invert its value) will trigger a forced update of active registers in PWM operator (0-2)"]
    #[inline(always)]
    pub fn op_force_up_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 3, 2, 1, 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The global enable of update of all active registers in MCPWM module"]
    #[inline(always)]
    pub fn global_up_en(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - a toggle (software invert its value) will trigger a forced update of all active registers in MCPWM module"]
    #[inline(always)]
    pub fn global_force_up(&mut self) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "When set and PWM_GLOBAL_UP_EN is set, update of active registers in PWM operator (0-2) are enabled"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn op_up_en(&mut self, n: u8) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, n * 2 + 2)
    }
    #[doc = "A toggle (software invert its value) will trigger a forced update of active registers in PWM operator (0-2)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_FORCE_UP` field.</div>"]
    #[inline(always)]
    pub fn op_force_up(&mut self, n: u8) -> crate::BitWriter<'_, UPDATE_CFG_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, UPDATE_CFG_SPEC>>::new(self, n * 2 + 3)
    }
}
#[doc = "`UPDATE_CFG` register"]
pub struct UPDATE_CFG_SPEC;
unsafe impl crate::RegisterSpec for UPDATE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x55;
}
