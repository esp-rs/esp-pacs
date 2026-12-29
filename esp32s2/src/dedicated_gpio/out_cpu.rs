#[doc = "Register `OUT_CPU` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CPU` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select GPIO out value configured by registers or CPU instructions for channel %s. 0: Configured by registers. 1: configured by CPU instructions.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_SOURCE {
    #[doc = "0: Output configured by registers."]
    Register = 0,
    #[doc = "1: Output configured by CPU instructions."]
    Cpu      = 1,
}
impl From<OUT_SOURCE> for bool {
    #[inline(always)]
    fn from(variant: OUT_SOURCE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUT_SOURCE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_SOURCE {
        match self.bits {
            false => OUT_SOURCE::Register,
            true => OUT_SOURCE::Cpu,
        }
    }
    #[doc = "Output configured by registers."]
    #[inline(always)]
    pub fn is_register(&self) -> bool {
        *self == OUT_SOURCE::Register
    }
    #[doc = "Output configured by CPU instructions."]
    #[inline(always)]
    pub fn is_cpu(&self) -> bool {
        *self == OUT_SOURCE::Cpu
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_SOURCE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Output configured by registers."]
    #[inline(always)]
    pub fn register(self) -> &'a mut REG::W {
        self.variant(OUT_SOURCE::Register)
    }
    #[doc = "Output configured by CPU instructions."]
    #[inline(always)]
    pub fn cpu(self) -> &'a mut REG::W {
        self.variant(OUT_SOURCE::Cpu)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Select GPIO out value configured by registers or CPU instructions for channel (0-7). 0: Configured by registers. 1: configured by CPU instructions."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SEL0` field.</div>"]
    #[inline(always)]
    pub fn sel(&self, n: u8) -> crate::BitReader<OUT_SOURCE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader<OUT_SOURCE>>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Select GPIO out value configured by registers or CPU instructions for channel (0-7). 0: Configured by registers. 1: configured by CPU instructions."]
    #[inline(always)]
    pub fn sel_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader<OUT_SOURCE>> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Select GPIO out value configured by registers or CPU instructions for channel (0-7). 0: Configured by registers. 1: configured by CPU instructions."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SEL0` field.</div>"]
    #[inline(always)]
    pub fn sel(&mut self, n: u8) -> crate::BitWriter<'_, OUT_CPU_SPEC, OUT_SOURCE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, OUT_CPU_SPEC, OUT_SOURCE>>::new(self, n)
    }
}
#[doc = "`OUT_CPU` register"]
pub struct OUT_CPU_SPEC;
unsafe impl crate::RegisterSpec for OUT_CPU_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
