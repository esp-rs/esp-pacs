#[doc = "Register `COCPU_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COCPU_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "0: select ULP-RISCV. 1: select ULP-FSM\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum COCPU_SEL {
    #[doc = "0: Select ULP-RISC-V coprocessor."]
    UlpRiscv = 0,
    #[doc = "1: Select ULP-FSM coprocessor."]
    UlpFsm   = 1,
}
impl From<COCPU_SEL> for bool {
    #[inline(always)]
    fn from(variant: COCPU_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<COCPU_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COCPU_SEL {
        match self.bits {
            false => COCPU_SEL::UlpRiscv,
            true => COCPU_SEL::UlpFsm,
        }
    }
    #[doc = "Select ULP-RISC-V coprocessor."]
    #[inline(always)]
    pub fn is_ulp_riscv(&self) -> bool {
        *self == COCPU_SEL::UlpRiscv
    }
    #[doc = "Select ULP-FSM coprocessor."]
    #[inline(always)]
    pub fn is_ulp_fsm(&self) -> bool {
        *self == COCPU_SEL::UlpFsm
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, COCPU_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select ULP-RISC-V coprocessor."]
    #[inline(always)]
    pub fn ulp_riscv(self) -> &'a mut REG::W {
        self.variant(COCPU_SEL::UlpRiscv)
    }
    #[doc = "Select ULP-FSM coprocessor."]
    #[inline(always)]
    pub fn ulp_fsm(self) -> &'a mut REG::W {
        self.variant(COCPU_SEL::UlpFsm)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - ULP-RISCV clock force on"]
    #[inline(always)]
    pub fn cocpu_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:6 - Time from ULP-RISCV startup to pull down reset"]
    #[inline(always)]
    pub fn cocpu_start_2_reset_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x3f) as u8)
    }
    #[doc = "Bits 7:12 - Time from ULP-RISCV startup to send out RISCV_START_INT interrupt"]
    #[inline(always)]
    pub fn cocpu_start_2_intr_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bit 13 - Shut down ULP-RISCV"]
    #[inline(always)]
    pub fn cocpu_shut(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:21 - Time from shut down ULP-RISCV to disable clock"]
    #[inline(always)]
    pub fn cocpu_shut_2_clk_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bit 22 - This bit is used to reset ULP-RISCV"]
    #[inline(always)]
    pub fn cocpu_shut_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 0: select ULP-RISCV. 1: select ULP-FSM"]
    #[inline(always)]
    pub fn cocpu_sel(&self) -> crate::BitReader<COCPU_SEL> {
        <crate::BitReader<COCPU_SEL>>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 0: select ULP-FSM DONE signal. 1: select ULP-RISCV DONE signal"]
    #[inline(always)]
    pub fn cocpu_done_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - DONE signal. Write 1 to this bit, ULP-RISCV will go to HALT and the timer starts counting"]
    #[inline(always)]
    pub fn cocpu_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ULP-RISCV clock force on"]
    #[inline(always)]
    pub fn cocpu_clk_fo(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:6 - Time from ULP-RISCV startup to pull down reset"]
    #[inline(always)]
    pub fn cocpu_start_2_reset_dis(&mut self) -> crate::FieldWriter<'_, COCPU_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, COCPU_CTRL_SPEC, 6>>::new(self, 1)
    }
    #[doc = "Bits 7:12 - Time from ULP-RISCV startup to send out RISCV_START_INT interrupt"]
    #[inline(always)]
    pub fn cocpu_start_2_intr_en(&mut self) -> crate::FieldWriter<'_, COCPU_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, COCPU_CTRL_SPEC, 6>>::new(self, 7)
    }
    #[doc = "Bit 13 - Shut down ULP-RISCV"]
    #[inline(always)]
    pub fn cocpu_shut(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:21 - Time from shut down ULP-RISCV to disable clock"]
    #[inline(always)]
    pub fn cocpu_shut_2_clk_dis(&mut self) -> crate::FieldWriter<'_, COCPU_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, COCPU_CTRL_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bit 22 - This bit is used to reset ULP-RISCV"]
    #[inline(always)]
    pub fn cocpu_shut_reset_en(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 0: select ULP-RISCV. 1: select ULP-FSM"]
    #[inline(always)]
    pub fn cocpu_sel(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC, COCPU_SEL> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC, COCPU_SEL>>::new(self, 23)
    }
    #[doc = "Bit 24 - 0: select ULP-FSM DONE signal. 1: select ULP-RISCV DONE signal"]
    #[inline(always)]
    pub fn cocpu_done_force(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - DONE signal. Write 1 to this bit, ULP-RISCV will go to HALT and the timer starts counting"]
    #[inline(always)]
    pub fn cocpu_done(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Trigger ULP-RISCV register interrupt"]
    #[inline(always)]
    pub fn cocpu_sw_int_trigger(&mut self) -> crate::BitWriter<'_, COCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, COCPU_CTRL_SPEC>>::new(self, 26)
    }
}
#[doc = "`COCPU_CTRL` register"]
pub struct COCPU_CTRL_SPEC;
unsafe impl crate::RegisterSpec for COCPU_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x008a_0810;
}
