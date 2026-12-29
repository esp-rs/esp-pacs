#[doc = "Register `M0_MODE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `M0_MODE_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures M0 security level mode.\\\\ 0: tee_mode \\\\ 1: ree_mode0 \\\\ 2: ree_mode1 \\\\ 3: ree_mode2 \\\\\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SECURITY_MODE {
    #[doc = "0: TEE mode."]
    Tee  = 0,
    #[doc = "1: REE0 mode."]
    Ree0 = 1,
    #[doc = "2: REE1 mode."]
    Ree1 = 2,
    #[doc = "3: REE2 mode."]
    Ree2 = 3,
}
impl From<SECURITY_MODE> for u8 {
    #[inline(always)]
    fn from(variant: SECURITY_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SECURITY_MODE {
    type Ux = u8;
}
impl crate::IsEnum for SECURITY_MODE {}
impl crate::FieldReader<SECURITY_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SECURITY_MODE {
        match self.bits {
            0 => SECURITY_MODE::Tee,
            1 => SECURITY_MODE::Ree0,
            2 => SECURITY_MODE::Ree1,
            3 => SECURITY_MODE::Ree2,
            _ => unreachable!(),
        }
    }
    #[doc = "TEE mode."]
    #[inline(always)]
    pub fn is_tee(&self) -> bool {
        *self == SECURITY_MODE::Tee
    }
    #[doc = "REE0 mode."]
    #[inline(always)]
    pub fn is_ree0(&self) -> bool {
        *self == SECURITY_MODE::Ree0
    }
    #[doc = "REE1 mode."]
    #[inline(always)]
    pub fn is_ree1(&self) -> bool {
        *self == SECURITY_MODE::Ree1
    }
    #[doc = "REE2 mode."]
    #[inline(always)]
    pub fn is_ree2(&self) -> bool {
        *self == SECURITY_MODE::Ree2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SECURITY_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TEE mode."]
    #[inline(always)]
    pub fn tee(self) -> &'a mut REG::W {
        self.variant(SECURITY_MODE::Tee)
    }
    #[doc = "REE0 mode."]
    #[inline(always)]
    pub fn ree0(self) -> &'a mut REG::W {
        self.variant(SECURITY_MODE::Ree0)
    }
    #[doc = "REE1 mode."]
    #[inline(always)]
    pub fn ree1(self) -> &'a mut REG::W {
        self.variant(SECURITY_MODE::Ree1)
    }
    #[doc = "REE2 mode."]
    #[inline(always)]
    pub fn ree2(self) -> &'a mut REG::W {
        self.variant(SECURITY_MODE::Ree2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures M0 security level mode.\\\\ 0: tee_mode \\\\ 1: ree_mode0 \\\\ 2: ree_mode1 \\\\ 3: ree_mode2 \\\\"]
    #[inline(always)]
    pub fn m0_mode(&self) -> crate::FieldReader<SECURITY_MODE> {
        <crate::FieldReader<SECURITY_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set 1 to lock m0 tee configuration"]
    #[inline(always)]
    pub fn m0_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures M0 security level mode.\\\\ 0: tee_mode \\\\ 1: ree_mode0 \\\\ 2: ree_mode1 \\\\ 3: ree_mode2 \\\\"]
    #[inline(always)]
    pub fn m0_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, M0_MODE_CTRL_SPEC, 2, SECURITY_MODE, crate::Safe> {
        <crate::FieldWriter<'_, M0_MODE_CTRL_SPEC, 2, SECURITY_MODE, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set 1 to lock m0 tee configuration"]
    #[inline(always)]
    pub fn m0_lock(&mut self) -> crate::BitWriter<'_, M0_MODE_CTRL_SPEC> {
        <crate::BitWriter<'_, M0_MODE_CTRL_SPEC>>::new(self, 2)
    }
}
#[doc = "`M0_MODE_CTRL` register"]
pub struct M0_MODE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for M0_MODE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
