#[doc = "Register `COMD%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMD%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Opcode part of command %s.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OPCODE {
    #[doc = "1: WRITE opcode"]
    Write  = 1,
    #[doc = "2: STOP opcode"]
    Stop   = 2,
    #[doc = "3: READ opcode"]
    Read   = 3,
    #[doc = "4: END opcode"]
    End    = 4,
    #[doc = "6: RSTART opcode"]
    Rstart = 6,
}
impl From<OPCODE> for u8 {
    #[inline(always)]
    fn from(variant: OPCODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OPCODE {
    type Ux = u8;
}
impl crate::IsEnum for OPCODE {}
impl crate::FieldReader<OPCODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<OPCODE> {
        match self.bits {
            1 => Some(OPCODE::Write),
            2 => Some(OPCODE::Stop),
            3 => Some(OPCODE::Read),
            4 => Some(OPCODE::End),
            6 => Some(OPCODE::Rstart),
            _ => None,
        }
    }
    #[doc = "WRITE opcode"]
    #[inline(always)]
    pub fn is_write(&self) -> bool {
        *self == OPCODE::Write
    }
    #[doc = "STOP opcode"]
    #[inline(always)]
    pub fn is_stop(&self) -> bool {
        *self == OPCODE::Stop
    }
    #[doc = "READ opcode"]
    #[inline(always)]
    pub fn is_read(&self) -> bool {
        *self == OPCODE::Read
    }
    #[doc = "END opcode"]
    #[inline(always)]
    pub fn is_end(&self) -> bool {
        *self == OPCODE::End
    }
    #[doc = "RSTART opcode"]
    #[inline(always)]
    pub fn is_rstart(&self) -> bool {
        *self == OPCODE::Rstart
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, OPCODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "WRITE opcode"]
    #[inline(always)]
    pub fn write(self) -> &'a mut REG::W {
        self.variant(OPCODE::Write)
    }
    #[doc = "STOP opcode"]
    #[inline(always)]
    pub fn stop(self) -> &'a mut REG::W {
        self.variant(OPCODE::Stop)
    }
    #[doc = "READ opcode"]
    #[inline(always)]
    pub fn read(self) -> &'a mut REG::W {
        self.variant(OPCODE::Read)
    }
    #[doc = "END opcode"]
    #[inline(always)]
    pub fn end(self) -> &'a mut REG::W {
        self.variant(OPCODE::End)
    }
    #[doc = "RSTART opcode"]
    #[inline(always)]
    pub fn rstart(self) -> &'a mut REG::W {
        self.variant(OPCODE::Rstart)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:13 - Configures command 0. \\\\ It consists of three parts:\\\\ op_code is the command\\\\ 1: WRITE\\\\ 2: STOP\\\\ 3: READ\\\\ 4: END\\\\ 6: RSTART\\\\ Byte_num represents the number of bytes that need to be sent or received.\\\\ ack_check_en, ack_exp and ack are used to control the ACK bit. See I2C cmd structure <a href=fig:i2c-cmd-structure\">link</a> for more information. \\\\\\tododone{for CJ, please add a hyperlink for I2C CMD structure.CJ: done.}\""]
    #[inline(always)]
    pub fn command(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 0:7 - Number of bytes to be sent or received for command %s."]
    #[inline(always)]
    pub fn byte_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Acknowledge check enable for command %s."]
    #[inline(always)]
    pub fn ack_check_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Acknowledge expected for command %s."]
    #[inline(always)]
    pub fn ack_exp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Acknowledge value for command %s."]
    #[inline(always)]
    pub fn ack_value(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:13 - Opcode part of command %s."]
    #[inline(always)]
    pub fn opcode(&self) -> crate::FieldReader<OPCODE> {
        <crate::FieldReader<OPCODE>>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 31 - Represents whether command 0 is done in I2C Master mode.\\\\ 0: Not done \\\\ 1: Done \\\\"]
    #[inline(always)]
    pub fn command_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - Configures command 0. \\\\ It consists of three parts:\\\\ op_code is the command\\\\ 1: WRITE\\\\ 2: STOP\\\\ 3: READ\\\\ 4: END\\\\ 6: RSTART\\\\ Byte_num represents the number of bytes that need to be sent or received.\\\\ ack_check_en, ack_exp and ack are used to control the ACK bit. See I2C cmd structure <a href=fig:i2c-cmd-structure\">link</a> for more information. \\\\\\tododone{for CJ, please add a hyperlink for I2C CMD structure.CJ: done.}\""]
    #[inline(always)]
    pub fn command(&mut self) -> crate::FieldWriter<'_, COMD_SPEC, 14, u16> {
        <crate::FieldWriter<'_, COMD_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 0:7 - Number of bytes to be sent or received for command %s."]
    #[inline(always)]
    pub fn byte_num(&mut self) -> crate::FieldWriter<'_, COMD_SPEC, 8> {
        <crate::FieldWriter<'_, COMD_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Acknowledge check enable for command %s."]
    #[inline(always)]
    pub fn ack_check_en(&mut self) -> crate::BitWriter<'_, COMD_SPEC> {
        <crate::BitWriter<'_, COMD_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Acknowledge expected for command %s."]
    #[inline(always)]
    pub fn ack_exp(&mut self) -> crate::BitWriter<'_, COMD_SPEC> {
        <crate::BitWriter<'_, COMD_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Acknowledge value for command %s."]
    #[inline(always)]
    pub fn ack_value(&mut self) -> crate::BitWriter<'_, COMD_SPEC> {
        <crate::BitWriter<'_, COMD_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:13 - Opcode part of command %s."]
    #[inline(always)]
    pub fn opcode(&mut self) -> crate::FieldWriter<'_, COMD_SPEC, 3, OPCODE> {
        <crate::FieldWriter<'_, COMD_SPEC, 3, OPCODE>>::new(self, 11)
    }
    #[doc = "Bit 31 - Represents whether command 0 is done in I2C Master mode.\\\\ 0: Not done \\\\ 1: Done \\\\"]
    #[inline(always)]
    pub fn command_done(&mut self) -> crate::BitWriter<'_, COMD_SPEC> {
        <crate::BitWriter<'_, COMD_SPEC>>::new(self, 31)
    }
}
#[doc = "`COMD%s` register"]
pub struct COMD_SPEC;
unsafe impl crate::RegisterSpec for COMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
