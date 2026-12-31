--Zerg Overlord
--Zerg Overlord
--scripted by Zedja
local SET_ZERG=0xe06
local CARD_HATCHERY=270000606
local s,id=GetID()
function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)
	--Link Materials: 2 EARTH Insect monsters, including a "Zerg" monster
	Link.AddProcedure(c,s.matfilter,2,2,s.lcheck)
	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e) return e:GetHandler():IsFaceup() and e:GetHandler():GetDestination()~=LOCATION_EXTRA end)
	e1:SetValue(LOCATION_DECKSHF)
	c:RegisterEffect(e1)
	--Your opponent cannot target "Zerg" Spells/Traps you control with card effects
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD)
	e2:SetProperty(EFFECT_FLAG_IGNORE_IMMUNE)
	e2:SetCode(EFFECT_CANNOT_BE_EFFECT_TARGET)
	e2:SetRange(LOCATION_MZONE)
	e2:SetTargetRange(LOCATION_ONFIELD,0)
	e2:SetTarget(function(e,c) return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsSpellTrap() end)
	e2:SetValue(aux.tgoval)
	c:RegisterEffect(e2)
	--Your opponent cannot target "Zerg" monsters this card points to with card effects
	local e3=e2:Clone()
	e3:SetTargetRange(LOCATION_MZONE,LOCATION_MZONE)
	e3:SetTarget(function(e,c) return c:IsFaceup() and c:IsSetCard(SET_ZERG) and e:GetHandler():GetLinkedGroup():IsContains(c) end)
	c:RegisterEffect(e3)
	--Place 1 "Zerg Hatchery" or 1 "Zerg" Continuous Trap from your GY face-up on your field
	local e4=Effect.CreateEffect(c)
	e4:SetDescription(aux.Stringid(id,0))
	e4:SetCategory(CATEGORY_LEAVE_GRAVE)
	e4:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e4:SetProperty(EFFECT_FLAG_DELAY)
	e4:SetCode(EVENT_SPSUMMON_SUCCESS)
	e4:SetCountLimit(1,id)
	e4:SetCondition(function(e) return e:GetHandler():IsLinkSummoned() end)
	e4:SetTarget(s.pltg)
	e4:SetOperation(s.plop)
	c:RegisterEffect(e4)
end
s.listed_names={id,CARD_HATCHERY}
s.listed_series={SET_ZERG}
s.material_setcode=SET_ZERG
function s.matfilter(c,lc,sumtype,tp)
	return c:IsAttribute(ATTRIBUTE_EARTH,lc,sumtype,tp) and c:IsRace(RACE_INSECT,lc,sumtype,tp)
end
function s.lcheck(g,lc,sumtype,tp)
	return g:IsExists(Card.IsSetCard,1,nil,SET_ZERG,lc,sumtype,tp)
end
function s.plfilter(c,tp,szone_chk)
	return not c:IsForbidden() and c:CheckUniqueOnField(tp)
		and (c:IsCode(CARD_HATCHERY) or (szone_chk and c:IsSetCard(SET_ZERG) and c:IsContinuousTrap()))
end
function s.pltg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.plfilter,tp,LOCATION_GRAVE,0,1,nil,tp,Duel.GetLocationCount(tp,LOCATION_SZONE)>0) end
	Duel.SetOperationInfo(0,CATEGORY_LEAVE_GRAVE,nil,1,tp,LOCATION_GRAVE)
end
function s.plop(e,tp,eg,ep,ev,re,r,rp)
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TOFIELD)
	local sc=Duel.SelectMatchingCard(tp,aux.NecroValleyFilter(s.plfilter),tp,LOCATION_GRAVE,0,1,1,nil,tp,Duel.GetLocationCount(tp,LOCATION_SZONE)>0):GetFirst()
	if not sc then return end
	if sc:IsFieldSpell() then
		local fc=Duel.GetFieldCard(tp,LOCATION_FZONE,0)
		if fc then
			Duel.SendtoGrave(fc,REASON_RULE)
			Duel.BreakEffect()
		end
		Duel.MoveToField(sc,tp,tp,LOCATION_FZONE,POS_FACEUP,true)
	else
		Duel.MoveToField(sc,tp,tp,LOCATION_SZONE,POS_FACEUP,true)
	end
end
