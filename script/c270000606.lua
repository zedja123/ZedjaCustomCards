--Zerg Hatchery
--Zerg Hatchery
--scripted by Zedja
local SET_ZERG=0xe06
local TOKEN_LARVA=270000699
local COUNTER_EVOLUTION=0xe06
local CARD_DRONE=270000600
local CARD_QUEEN=270000601
local s,id=GetID()
function s.initial_effect(c)
	c:EnableCounterPermit(COUNTER_EVOLUTION)
	c:SetCounterLimit(COUNTER_EVOLUTION,3)
	--When this card is activated: You can add 1 "Zerg" Continuous Trap or "Zerg Queen" from your Deck to your hand
	local e1=Effect.CreateEffect(c)
	e1:SetDescription(aux.Stringid(id,0))
	e1:SetCategory(CATEGORY_TOHAND+CATEGORY_SEARCH)
	e1:SetType(EFFECT_TYPE_ACTIVATE)
	e1:SetCode(EVENT_FREE_CHAIN)
	e1:SetTarget(s.acttg)
	e1:SetOperation(s.actop)
	c:RegisterEffect(e1)
	--Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e2:SetCode(EVENT_SPSUMMON_SUCCESS)
	e2:SetRange(LOCATION_FZONE)
	e2:SetOperation(s.ctop)
	c:RegisterEffect(e2)
	--Special Summon up to 2 "Larva Tokens"
	local e3=Effect.CreateEffect(c)
	e3:SetDescription(aux.Stringid(id,2))
	e3:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_TOKEN+CATEGORY_TODECK)
	e3:SetType(EFFECT_TYPE_IGNITION)
	e3:SetRange(LOCATION_FZONE)
	e3:SetCountLimit(1,{id,1})
	e3:SetTarget(s.tktg)
	e3:SetOperation(s.tkop)
	c:RegisterEffect(e3)
	--Special Summon as many "Larva Tokens" as Evolution Counters removed
	local e4=Effect.CreateEffect(c)
	e4:SetDescription(aux.Stringid(id,3))
	e4:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_TOKEN)
	e4:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_TRIGGER_O)
	e4:SetProperty(EFFECT_FLAG_DELAY+EFFECT_FLAG_DAMAGE_STEP)
	e4:SetCode(EVENT_LEAVE_FIELD)
	e4:SetRange(LOCATION_FZONE)
	e4:SetCountLimit(1,{id,2})
	e4:SetCondition(s.leavecon)
	e4:SetCost(s.leavecost)
	e4:SetTarget(s.leavetg)
	e4:SetOperation(s.leaveop)
	c:RegisterEffect(e4)
end
s.listed_names={CARD_QUEEN,CARD_DRONE,TOKEN_LARVA}
s.listed_series={SET_ZERG}
s.counter_place_list={COUNTER_EVOLUTION}
function s.thfilter(c)
	return c:IsAbleToHand() and (c:IsCode(CARD_QUEEN) or (c:IsSetCard(SET_ZERG) and c:IsContinuousTrap()))
end
function s.acttg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return true end
	Duel.SetPossibleOperationInfo(0,CATEGORY_TOHAND,nil,1,tp,LOCATION_DECK)
end
function s.actop(e,tp,eg,ep,ev,re,r,rp)
	if not e:GetHandler():IsRelateToEffect(e) or Duel.HasFlagEffect(tp,id) then return end
	local g=Duel.GetMatchingGroup(s.thfilter,tp,LOCATION_DECK,0,nil)
	if #g>0 and Duel.SelectYesNo(tp,aux.Stringid(id,1)) then
		Duel.RegisterFlagEffect(tp,id,RESET_PHASE|PHASE_END,0,1)
		Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_ATOHAND)
		local sg=g:Select(tp,1,1,nil)
		Duel.SendtoHand(sg,nil,REASON_EFFECT)
		Duel.ConfirmCards(1-tp,sg)
	end
end
function s.ctfilter(c,tp)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsFusionMonster() and c:IsControler(tp)
end
function s.ctop(e,tp,eg,ep,ev,re,r,rp)
	if eg:IsExists(s.ctfilter,1,nil,tp) then
		e:GetHandler():AddCounter(COUNTER_EVOLUTION,1)
	end
end
function s.tktg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return s.maxlarva(tp)>0 and s.canlarva(tp) end
	Duel.SetOperationInfo(0,CATEGORY_TOKEN,nil,1,tp,0)
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,0)
	Duel.SetPossibleOperationInfo(0,CATEGORY_TODECK,nil,1,tp,LOCATION_GRAVE)
end
function s.tdfilter(c)
	return (c:IsCode(CARD_DRONE) or (c:IsSetCard(SET_ZERG) and c:IsContinuousTrap())) and c:IsAbleToDeck()
end
function s.tkop(e,tp,eg,ep,ev,re,r,rp)
	local ft=math.min(s.maxlarva(tp),2)
	if ft>0 and s.canlarva(tp) then
		local ct=1
		if ft>1 then
			Duel.Hint(HINT_SELECTMSG,tp,aux.Stringid(id,5))
			ct=Duel.AnnounceNumberRange(tp,1,ft)
		end
		s.spawn(e,tp,ct)
		local g=Duel.GetMatchingGroup(aux.NecroValleyFilter(s.tdfilter),tp,LOCATION_GRAVE,0,nil)
		if #g>0 and Duel.SelectYesNo(tp,aux.Stringid(id,4)) then
			Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TODECK)
			local sg=g:Select(tp,1,1,nil)
			Duel.HintSelection(sg)
			Duel.BreakEffect()
			Duel.SendtoDeck(sg,nil,SEQ_DECKBOTTOM,REASON_EFFECT)
		end
	end
	s.lock(e,tp)
end
function s.leavefilter(c,tp)
	return c:IsPreviousControler(tp) and c:IsPreviousLocation(LOCATION_MZONE) and c:IsPreviousPosition(POS_FACEUP)
		and c:IsPreviousSetCard(SET_ZERG) and c:IsPreviousTypeOnField(TYPE_FUSION)
end
function s.leavecon(e,tp,eg,ep,ev,re,r,rp)
	return eg:IsExists(s.leavefilter,1,nil,tp)
end
function s.leavecost(e,tp,eg,ep,ev,re,r,rp,chk)
	local c=e:GetHandler()
	if chk==0 then return c:IsCanRemoveCounter(tp,COUNTER_EVOLUTION,1,REASON_COST) end
	local max=math.max(1,math.min(c:GetCounter(COUNTER_EVOLUTION),s.maxlarva(tp)))
	local ct=1
	if max>1 then
		Duel.Hint(HINT_SELECTMSG,tp,aux.Stringid(id,6))
		ct=Duel.AnnounceNumberRange(tp,1,max)
	end
	c:RemoveCounter(tp,COUNTER_EVOLUTION,ct,REASON_COST)
	e:SetLabel(ct)
end
function s.leavetg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return s.maxlarva(tp)>0 and s.canlarva(tp) end
	local ct=e:GetLabel()
	Duel.SetTargetParam(ct)
	Duel.SetOperationInfo(0,CATEGORY_TOKEN,nil,ct,tp,0)
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,ct,tp,0)
end
function s.leaveop(e,tp,eg,ep,ev,re,r,rp)
	local ct=Duel.GetChainInfo(0,CHAININFO_TARGET_PARAM)
	if s.maxlarva(tp)>=ct and s.canlarva(tp) then
		s.spawn(e,tp,ct)
	end
end
function s.larvasum(e,c)
	return not c:IsSetCard(SET_ZERG)
end
function s.larvamat(e,c,sumtype,tp)
	if not c or c:IsSetCard(SET_ZERG) then return false end
	return sumtype==SUMMON_TYPE_FUSION or sumtype==SUMMON_TYPE_SYNCHRO or sumtype==SUMMON_TYPE_LINK
end
function s.canlarva(tp)
	return Duel.IsPlayerCanSpecialSummonMonster(tp,TOKEN_LARVA,0,TYPES_TOKEN,0,0,1,RACE_INSECT,ATTRIBUTE_EARTH)
end
function s.maxlarva(tp)
	local ft=Duel.GetLocationCount(tp,LOCATION_MZONE)
	if ft>1 and Duel.IsPlayerAffectedByEffect(tp,CARD_BLUEEYES_SPIRIT) then ft=1 end
	return ft
end
function s.spawn(e,tp,ct)
	local c=e:GetHandler()
	for i=1,ct do
		local token=Duel.CreateToken(tp,TOKEN_LARVA)
		if Duel.SpecialSummonStep(token,0,tp,tp,false,false,POS_FACEUP) then
			--Cannot be Tributed for a Tribute Summon, except for a "Zerg" monster
			local e1=Effect.CreateEffect(c)
			e1:SetType(EFFECT_TYPE_SINGLE)
			e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
			e1:SetCode(EFFECT_UNRELEASABLE_SUM)
			e1:SetValue(s.larvasum)
			e1:SetReset(RESET_EVENT|RESETS_STANDARD)
			token:RegisterEffect(e1,true)
			--Cannot be used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster
			local e2=Effect.CreateEffect(c)
			e2:SetDescription(aux.Stringid(id,7))
			e2:SetType(EFFECT_TYPE_SINGLE)
			e2:SetProperty(EFFECT_FLAG_CANNOT_DISABLE+EFFECT_FLAG_CLIENT_HINT)
			e2:SetCode(EFFECT_CANNOT_BE_MATERIAL)
			e2:SetValue(s.larvamat)
			e2:SetReset(RESET_EVENT|RESETS_STANDARD)
			token:RegisterEffect(e2,true)
		end
	end
	Duel.SpecialSummonComplete()
end
function s.lock(e,tp)
	--You cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters
	local e1=Effect.CreateEffect(e:GetHandler())
	e1:SetDescription(aux.Stringid(id,8))
	e1:SetType(EFFECT_TYPE_FIELD)
	e1:SetProperty(EFFECT_FLAG_PLAYER_TARGET+EFFECT_FLAG_CLIENT_HINT)
	e1:SetCode(EFFECT_CANNOT_SPECIAL_SUMMON)
	e1:SetTargetRange(1,0)
	e1:SetTarget(function(e,c) return c:IsLocation(LOCATION_EXTRA) and not c:IsSetCard(SET_ZERG) end)
	e1:SetReset(RESET_PHASE|PHASE_END)
	Duel.RegisterEffect(e1,tp)
	--"Clock Lizard" check
	aux.addTempLizardCheck(e:GetHandler(),tp,function(e,c) return not c:IsOriginalSetCard(SET_ZERG) end)
end
